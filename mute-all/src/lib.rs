use std::{
   cell::{
      Cell,
      RefCell,
   },
   collections::HashSet,
};

use exports::sunbird::plugin::ui_handler::Event;
use sunbird::plugin::{
   discord::{
      Response,
      get,
   },
   discord_write::{
      Write,
      WriteMethod,
      send,
   },
   gateway::{
      Filter,
      Payload,
      Subscription,
      subscribe,
   },
   json::Value,
   log::{
      Level,
      write,
   },
   stores::{
      self,
      sql,
   },
   types::Place,
   ui::{
      Button,
      ButtonStyle,
      Component,
      Mounted,
      Node,
      mount,
      toast,
   },
};
use sunbird_sdk::Slot;

const MUTED: &str = r#"{"muted":true,"mute_config":{"end_time":null,"selected_time_window":-1}}"#;
const JUST_JOINED: &str = "SELECT abs(strftime('%s', 'now') - strftime('%s', ?)) < 120";

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "auto",
      title = "Mute new servers",
      description = "Mutes every server you join from now on.",
      default = true
   )]
   auto: bool,
}

#[derive(Clone, Copy, sunbird_sdk::Tag)]
enum Hook {
   MuteAll,
   Joined,
}

struct ListButton {
   node:     Node,
   _mounted: Mounted,
}

thread_local! {
   static BUTTON: RefCell<Option<ListButton>> = const { RefCell::new(None) };
   static JOINS: RefCell<Option<Subscription>> = const { RefCell::new(None) };
   static HANDLED: RefCell<HashSet<u64>> = RefCell::new(HashSet::new());
   static BUSY: Cell<bool> = const { Cell::new(false) };
}

fn look(label: &str) -> Component {
   Component::Button(Button {
      label:    label.to_owned(),
      icon:     None,
      style:    ButtonStyle::Secondary,
      active:   false,
      disabled: false,
   })
}

fn relabel(label: &str) {
   BUTTON.with_borrow(|button| {
      if let Some(button) = button {
         let _ = button.node.update(&look(label));
      }
   });
}

fn accepted(response: Response) -> Result<String, String> {
   if (200..300).contains(&response.status) {
      Ok(response.body)
   } else {
      Err(format!("Discord answered {}", response.status))
   }
}

async fn patch(path: String, body: String) -> Result<(), String> {
   let request = Write {
      method: WriteMethod::Patch,
      path,
      body: Some(body),
   };
   let response = send(request).await.map_err(|err| err.name().to_owned())?;
   accepted(response).map(|_| ())
}

async fn mute_all() -> Result<usize, String> {
   let response = get("/users/@me/guilds".to_owned())
      .await
      .map_err(|err| err.name().to_owned())?;
   let servers = Value::parse(&accepted(response)?)
      .ok_or("the server list is not JSON")?
      .items()
      .iter()
      .filter_map(|server| server.get("id")?.unsigned())
      .map(|id| format!(r#""{id}":{MUTED}"#))
      .collect::<Vec<_>>();
   if !servers.is_empty() {
      patch(
         "/users/@me/guilds/settings".to_owned(),
         format!(r#"{{"guilds":{{{}}}}}"#, servers.join(",")),
      )
      .await?;
   }
   Ok(servers.len())
}

async fn just_joined(server: &Value) -> bool {
   let Some(joined) = server.get("joined_at").and_then(|at| at.text()) else {
      return false;
   };
   match sql(JUST_JOINED.to_owned(), vec![joined]).await {
      Ok(rows) => {
         matches!(
            rows.rows.first().and_then(|row| row.first()),
            Some(stores::Cell::Integer(1))
         )
      },
      Err(err) => {
         write(Level::Warn, &format!("could not read a join date: {err}"));
         false
      },
   }
}

struct MuteAll;

#[sunbird_sdk::plugin(
   platform: "desktop",
   grants: [gateway, discord_read, discord_write],
   settings: Options,
   tags: Hook,
   description: "Adds a button under Home in the server list that mutes every server you are in, and mutes new ones as you join them",
   version: "2.0.0",
   author: "LNTR612",
   min_sunbird: "2026.12.14.1516",
)]
impl Plugin for MuteAll {
   async fn init() -> Result<(), String> {
      let node = Node::create(Hook::MuteAll.into(), &look("Mute All"))?;
      match mount(Slot::ServerList.name(), &node) {
         Ok(mounted) => {
            BUTTON.set(Some(ListButton {
               node,
               _mounted: mounted,
            }));
         },
         Err(err) => {
            write(
               Level::Warn,
               &format!("no server list button: {}", err.name()),
            )
         },
      }
      let every = Filter {
         channel: None,
         guild:   None,
         author:  None,
      };
      JOINS.set(Some(subscribe(
         Hook::Joined.into(),
         sunbird_sdk::Event::GuildCreate.name(),
         every,
      )?));
      Ok(())
   }

   async fn ui_event(_tag: Hook, event: Event, _place: Place) {
      if !matches!(event, Event::Press) || BUSY.replace(true) {
         return;
      }
      relabel("Muting…");
      match mute_all().await {
         Ok(0) => toast("You are not in any servers"),
         Ok(1) => toast("Muted 1 server"),
         Ok(count) => toast(&format!("Muted {count} servers")),
         Err(err) => {
            write(Level::Warn, &format!("could not mute the servers: {err}"));
            toast("Couldn't mute your servers. Try again in a minute.");
         },
      }
      relabel("Mute All");
      BUSY.set(false);
   }

   async fn gateway_event(_tag: Hook, payload: &Payload) {
      if !Options::load().auto {
         return;
      }
      let server = payload.json();
      if server.get("lurker").and_then(|lurker| lurker.boolean()) == Some(true) {
         return;
      }
      let Some(id) = server.get("id").and_then(|id| id.unsigned()) else {
         return;
      };
      if !HANDLED.with_borrow_mut(|handled| handled.insert(id)) {
         return;
      }
      if just_joined(&server).await {
         let muted = patch(format!("/users/@me/guilds/{id}/settings"), MUTED.to_owned()).await;
         let Err(err) = muted else {
            return;
         };
         write(Level::Warn, &format!("could not mute a new server: {err}"));
         toast("Couldn't mute the server you just joined");
      }
      HANDLED.with_borrow_mut(|handled| handled.remove(&id));
   }
}
