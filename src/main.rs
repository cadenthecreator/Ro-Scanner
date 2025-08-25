mod roapi;
use std::time::{Duration, Instant};
use iced::Subscription;
use iced::advanced::image::Handle;
use iced::widget::{progress_bar, span};
use iced::widget::rich_text;
use iced::widget::scrollable;
use iced::widget::{button, text};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc};
use dark_light::Mode;
use iced::widget::{image, column, row};
use iced::{application, Element, Font, Length, Task, Theme};
use iced_aw::{spinner, SelectionList};
use iced_aw::style::selection_list::primary;
use tokio::sync::{Mutex, MutexGuard};
use crate::roapi::{Group, User};
use iced::time;

#[derive(Debug, Clone)]
enum Message {
    UserSelected(usize),
    GroupSelected(usize, Group),
    Link(String),
    ScanUser,
    ScanGroup,
    ScanGroupDeep,
    ScanComplete,
    ThumbnailGot(Handle),
    Tick
}

struct Scanner {
    users: Arc<Mutex<HashMap<u64, User>>>,
    groups: Arc<Mutex<HashMap<u64, Group>>>,
    user_select: Option<usize>,
    playerlist: Vec<String>,
    userlist: Vec<User>,
    grouplist: Vec<Group>,
    group_select: Option<usize>,
    group_desc: String,
    group_id: u64,
    player_name: String,
    player_id: u64,
    order: HashMap<u64, u64>,
    thumbnails: Arc<Mutex<HashMap<u64, Handle>>>,
    thumbnail: Handle,
    load_msg: Arc<Mutex<Option<String>>>,
}

impl Default for Scanner {
    fn default() -> Self {
        let mut out = Self{
            users: Arc::new(Default::default()),
            groups: Arc::new(Default::default()),
            user_select: None,
            playerlist: vec![],
            userlist: vec![],
            grouplist: vec![],
            group_select: None,
            player_name: "".to_string(),
            group_desc: "".to_string(),
            player_id: 0,
            group_id: 0,
            order: HashMap::new(),
            thumbnails: Arc::new(Default::default()),
            thumbnail: Handle::from_path("error.png"),
            load_msg: Arc::new(Default::default()),
        };
        // tokio::runtime::Runtime::new().unwrap().block_on(scan_group_without_groups(35163981, Arc::clone(&out.users)));
        out.groups.blocking_lock().insert(35008055, Group {
            name: "Temple of the Black Goddess".to_string(),
            description: "Join if you like snow and goddesses.

If enough people vouch you, and I feel like you're experienced you will get the priestess role.

".to_string(),
            id: 35008055,
            members: out.users.blocking_lock().values().map(|v| v.user_id).collect(),
        });



//         out.groups.blocking_lock().insert(10509761, Group {
//             name: "serpentskirt48".to_string(),
//             description: "hiiiiieeee
// group died long time ag o
// u can leav if u want or stay".to_string(),
//             id: 10509761,
//             members: out.users.blocking_lock().values().map(|v| v.user_id).collect(),
//         });
        // println!("total users: {}",out.users.blocking_lock().len());
        out.playerlist = out.users.blocking_lock().values().cloned().map(|v| format!("{v}")).collect::<Vec<String>>();
        out.userlist = out.users.blocking_lock().values().cloned().collect::<Vec<User>>();
        out.grouplist = out.groups.blocking_lock().values().cloned().collect::<Vec<Group>>();
        out.order = tally_up_groups(out.users.blocking_lock());
        out.grouplist.sort_by_key(|p| out.order.get(&p.id).copied().unwrap_or(0));
        out.grouplist.reverse();
        out
    }
}

impl Scanner {
    pub fn view(&self) -> Element<'_, Message> {
        let player_selection = SelectionList::new_with(
            &self.playerlist,
            |index, user| Message::UserSelected(index),
            12.,
            5.0,
            primary,
            self.user_select,
            Font::default()
        );
        let group_selection = SelectionList::new_with(
            &self.grouplist,
            |index, group| Message::GroupSelected(index, group.clone()),
            12.,
            5.0,
            primary,
            self.group_select,
            Font::default()
        );

        let mut view = column![];
        if let Some(msg) = self.load_msg.blocking_lock().clone() {
            view = view.push(
                row![
                    spinner::Spinner::new(),
                    text(msg)
                ]
            )
        }
        view = view.push(
            row![
                player_selection,
                group_selection,
            ].height(Length::FillPortion(2))
        )
        .push(scrollable(column![rich_text([
                span("Player:\nID: "),
                span(format!("{}\n",&self.player_id))
                .underline(true)
                .color(iced::Color::from_rgb8(0,102,204))
                .link(Message::Link(format!("https://www.roblox.com/users/{}/profile\n",&self.player_id))),
                span(format!("Name: {}\n",&self.player_name))]),
                image(&self.thumbnail).height(140).height(140),
                rich_text([span("Group:\nID: "),
                span(format!("{}\n",&self.group_id))
                .underline(true)
                .color(iced::Color::from_rgb8(0,102,204))
                .link(Message::Link(format!("https://www.roblox.com/communities/{}\n",&self.group_id))),
                span(format!("Instances: {}\n",self.order.get(&self.group_id).unwrap_or(&0))),
                span(format!("Description:\n{}",&self.group_desc))
            ])]).height(Length::FillPortion(1)).width(Length::Fill))
            .push(row![
                button(text("Scan Player").center()).width(Length::Fill).on_press(Message::ScanUser),
                button(text("Scan Group").center()).width(Length::Fill).on_press(Message::ScanGroup),
                button(text("Deep Scan Group").center()).width(Length::Fill).on_press(Message::ScanGroupDeep),
            ]);
        view.into()
    }
    fn rcalc_list(&mut self) {
        let playerlist_lock = self.users.try_lock();
        let grouplist_lock = self.groups.try_lock();
        if playerlist_lock.is_err() || grouplist_lock.is_err() {
            return;
        }
        let playerlist = playerlist_lock.unwrap();
        self.playerlist = playerlist.values().cloned().collect::<Vec<User>>().into_iter().map(|v| match v.groups.contains(&self.group_id) {
            true => format!("{} *",v),
            false => format!("{}",v),
        }).collect();
        self.grouplist = grouplist_lock.unwrap().values().cloned().collect::<Vec<Group>>();
        self.userlist = playerlist.values().cloned().collect::<Vec<User>>();
        println!("recalculated");
        self.order = tally_up_groups(playerlist);
        self.grouplist.sort_by_key(|p| self.order.get(&p.id).copied().unwrap_or(0));
        self.grouplist.reverse();
    }
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::UserSelected(indx) => {
                let user = self.userlist.get(indx).unwrap().clone();
                self.player_name = user.display_name;
                self.player_id = user.user_id;
                self.user_select = Some(indx);
                self.thumbnail = Handle::from_path("error.png");
                Task::perform(get_thumbnail(user.user_id, Arc::clone(&self.thumbnails)), Message::ThumbnailGot)
            }
            Message::GroupSelected(indx, group) => {
                self.group_desc = group.description;
                self.group_id = group.id;
                self.group_select = Some(indx);
                self.rcalc_list();
                Task::none()
            },
            Message::ScanUser =>{
                if self.user_select.is_some() {
                    *self.load_msg.blocking_lock() = Some(format!("Scanning User... {}", self.userlist.get(self.user_select.unwrap_or_default()).unwrap().display_name));
                    Task::perform(scan_user(self.userlist.get(self.user_select.unwrap_or_default()).unwrap().user_id,Arc::clone(&self.groups), Arc::clone(&self.users), Arc::clone(&self.load_msg)),|_| Message::ScanComplete)
                } else {
                    Task::none()
                }
            }
            Message::ScanGroup => {
                if self.group_select.is_some() {
                    *self.load_msg.blocking_lock() = Some(format!("Scanning Group... {}", self.grouplist.get(self.group_select.unwrap_or_default()).unwrap().name));
                    Task::perform(scan_group_without_groups(self.grouplist.get(self.group_select.unwrap_or_default()).unwrap().id, Arc::clone(&self.users), Arc::clone(&self.load_msg)),|_| Message::ScanComplete)
                } else {
                    Task::none()
                }
            },
            Message::ScanGroupDeep => {
                if self.group_select.is_some() {
                    *self.load_msg.blocking_lock() = Some(format!("Deep Scanning Group... {}", self.grouplist.get(self.group_select.unwrap_or_default()).unwrap().name));
                    Task::perform(scan_group(self.grouplist.get(self.group_select.unwrap_or_default()).unwrap().id, Arc::clone(&self.users), Arc::clone(&self.groups), Arc::clone(&self.load_msg)), |_| Message::ScanComplete)
                } else {
                    Task::none()
                }
            },
            Message::ScanComplete => {
                println!("done scanning...");
                *self.load_msg.blocking_lock() = None;
                self.rcalc_list();
                Task::none()
            },
            Message::ThumbnailGot(handle) => {
                self.thumbnail = handle;
                Task::none()
            }
            Message::Link(url) => {
                webbrowser::open(&url).unwrap();
                Task::none()
            },
            Message::Tick => {
                Task::none()
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.load_msg.blocking_lock().is_some() {
            time::every(Duration::from_nanos(1)).map(|_| Message::Tick)

        } else {
            Subscription::none()
        }
    }

    pub fn theme(&self) -> Theme {
        match dark_light::detect() {
            Ok(t) => {match t {
                Mode::Dark => {Theme::Dark}
                Mode::Light => {Theme::Light}
                Mode::Unspecified => {Theme::Dark}
            }}
            Err(_) => {Theme::Dark}
        }
    }
}

fn tally_up_groups(mut users: MutexGuard<HashMap<u64, User>>) -> HashMap<u64, u64> {
    users.iter_mut().fold(HashMap::new(),|mut acc, (_id, user)| {
        user.groups.iter().for_each(|group| {
            acc.insert(*group, *acc.get(group).unwrap_or(&0)+1);
        });
        acc
    })
}

async fn scan_group(id: u64, users: Arc<Mutex<HashMap<u64, User>>> , groups: Arc<Mutex<HashMap<u64, Group>>>, load_msg: Arc<Mutex<Option<String>>>) -> HashSet<u64> {
    roapi::get_members(id,  &mut *users.lock().await, &mut *groups.lock().await, load_msg).await
}

async fn scan_group_without_groups(id: u64, users: Arc<Mutex<HashMap<u64, User>>>, load_msg: Arc<Mutex<Option<String>>>) -> HashSet<u64> {
    roapi::get_members_without_groups(id,  &mut *users.lock().await, load_msg).await
}

async fn scan_user(id: u64, groups: Arc<Mutex<HashMap<u64, Group>>>, users: Arc<Mutex<HashMap<u64, User>>>, load_msg: Arc<Mutex<Option<String>>>) -> HashSet<u64> {
    roapi::get_groups(id, &mut *groups.lock().await, &mut *users.lock().await, load_msg).await
}

async fn get_thumbnail(id: u64, thumbnails: Arc<Mutex<HashMap<u64, Handle>>>) -> Handle {
    let thumbnails_unlocked = &mut *thumbnails.lock().await;
    roapi::get_thumbnail(id,  thumbnails_unlocked).await
}
fn main() -> iced::Result {
    application("Ro Scanner", Scanner::update, Scanner::view).theme(Scanner::theme).subscription(Scanner::subscription).run()
}
