use phoenix_runtime::{
   Decoration,
   markup::local_offset,
};
use plugin_harness::{
   App,
   Host,
   User,
   scenario,
};

/// 2021-03-12T12:00:00Z.
const MARCH_2021: &str = "2021-03-12T12:00:00.000000+00:00";
const MARCH_2021_SECS: i64 = 1_615_550_400;

/// The day the plugin shows for [`MARCH_2021`] in the time zone the checks
/// run in: 12 March, or 13 March east of UTC+12.
fn march_2021() -> String {
   let day = |secs: i64| secs.div_euclid(86_400);
   let shift = day(MARCH_2021_SECS + local_offset(MARCH_2021_SECS)) - day(MARCH_2021_SECS);
   format!("{} Mar 2021", 12 + shift)
}

fn on_phone(app: &App) -> bool {
   matches!(app.host(), Host::Android | Host::Ios)
}

/// What the plugin says about `user`: its profile section on phones, the toast
/// its menu row shows on desktop. Empty when it says nothing.
fn said(app: &App, user: User) -> Vec<String> {
   if on_phone(app) {
      return app
         .decorations(Decoration::ProfileSection, user.id())
         .iter()
         .map(|drawn| drawn.text())
         .collect();
   }
   let row = app.user_action();
   if !row.shown_on(user) {
      return Vec::new();
   }
   row.press(user);
   app.toasts()
}

scenario!(shows_when_a_friendship_started, |app| {
   let friend = app.user();
   friend.friend_since(MARCH_2021);
   app.restart();

   let said = said(app, friend);
   assert_eq!(said.len(), 1);
   let opening = format!("Friends since {} (", march_2021());
   assert!(said[0].starts_with(&opening), "said {said:?}");
   assert!(said[0].ends_with(" years)"), "said {said:?}");
   // It reads Phoenix's store and asks Discord nothing.
   let asked = format!("{:?}", app.requests());
   assert!(!asked.contains("relationships"), "asked Discord {asked}");
});

scenario!(leaves_out_how_long_when_asked, |app| {
   let friend = app.user();
   friend.friend_since(MARCH_2021);
   app.setting("showDuration").switch(false);
   app.restart();

   assert_eq!(said(app, friend), [format!(
      "Friends since {}",
      march_2021()
   )]);
});

scenario!(shows_pending_requests_both_ways, |app| {
   let theirs = app.user();
   let ours = app.user();
   theirs.requested_on(MARCH_2021);
   ours.requested_by_me();
   app.setting("showDuration").switch(false);
   app.restart();

   let incoming = format!("They sent you a friend request on {}", march_2021());
   // Phoenix keeps no time for a request the account sent.
   let outgoing = "You sent a friend request".to_owned();
   assert_eq!(said(app, theirs), [incoming.clone()]);
   let expected = if on_phone(app) {
      vec![outgoing]
   } else {
      // Toasts pile up across presses.
      vec![incoming, outgoing]
   };
   assert_eq!(said(app, ours), expected);
});

scenario!(hides_requests_when_asked, |app| {
   let theirs = app.user();
   theirs.requested_on(MARCH_2021);
   app.setting("showRequests").switch(false);
   app.restart();

   assert!(said(app, theirs).is_empty());
});

scenario!(says_nothing_about_strangers_or_blocked_users, |app| {
   let stranger = app.user();
   let blocked = app.user();
   blocked.blocked_since(MARCH_2021);
   app.restart();

   assert!(said(app, stranger).is_empty());
   assert!(said(app, blocked).is_empty());
});

scenario!(follows_a_friendship_that_ends, |app| {
   let friend = app.user();
   friend.friend_since(MARCH_2021);
   app.restart();
   assert_eq!(said(app, friend).len(), 1);

   friend.blocked_since(MARCH_2021);
   app.restart();
   assert!(said(app, friend).is_empty());
});
