mod roapi;
use iced::widget::span;
use iced::widget::rich_text;
use iced::widget::scrollable;
use iced::widget::{button, text};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use dark_light::Mode;
use iced::widget::{column, row};
use iced::{application, Element, Font, Length, Task, Theme};
use iced_aw::SelectionList;
use iced_aw::style::selection_list::primary;
use tokio::sync::Mutex;
use crate::roapi::{get_groups, Group, User};

#[derive(Debug, Clone)]
enum Message {
    UserSelected(usize, User),
    GroupSelected(usize, Group),
    Link(String),
    ScanUser,
    ScanGroup,
    ScanGroupDeep,
    ScanComplete,
}

struct Scanner {
    users: Arc<Mutex<HashMap<u64, User>>>,
    groups: Arc<Mutex<HashMap<u64, Group>>>,
    user_select: Option<usize>,
    playerlist: Vec<User>,
    grouplist: Vec<Group>,
    group_select: Option<usize>,
    group_desc: String,
    group_id: u64,
    player_name: String,
    player_id: u64,
    order: HashMap<u64, u64>,
}

impl Default for Scanner {
    fn default() -> Self {
        let mut out = Self{
            users: Arc::new(Default::default()),
            groups: Arc::new(Default::default()),
            user_select: None,
            playerlist: vec![],
            grouplist: vec![],
            group_select: None,
            player_name: "".to_string(),
            group_desc: "".to_string(),
            player_id: 0,
            group_id: 0,
            order: HashMap::new(),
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
        // println!("total users: {}",out.users.blocking_lock().len());
        out.playerlist = out.users.blocking_lock().values().cloned().collect::<Vec<User>>();
        out.grouplist = out.groups.blocking_lock().values().cloned().collect::<Vec<Group>>();
        out.order = tally_up_groups(Arc::clone(&out.users));
        out.grouplist.sort_by_key(|p| out.order.get(&p.id).copied().unwrap_or(0));
        out.grouplist.reverse();
        out
    }
}

impl Scanner {
    pub fn view(&self) -> Element<'_, Message> {
        let player_selection = SelectionList::new_with(
            &*self.playerlist,
            |index, user| Message::UserSelected(index, user.clone()),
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

        column![
            row![
                player_selection,
                group_selection,
            ].height(Length::FillPortion(4)),
            scrollable(rich_text([
                span("Player:\nID: "),
                span(format!("{}\n",&self.player_id))
                .underline(true)
                .color(iced::Color::from_rgb8(0,102,204))
                .link(Message::Link(format!("https://www.roblox.com/users/{}/profile\n",&self.player_id))),
                span(format!("Name: {}\n",&self.player_name)),
                span("Group:\nID: "),
                span(format!("{}\n",&self.group_id))
                .underline(true)
                .color(iced::Color::from_rgb8(0,102,204))
                .link(Message::Link(format!("https://www.roblox.com/communities/{}\n",&self.group_id))),
                span(format!("Instances: {}\n",self.order.get(&self.group_id).unwrap_or(&0))),
                span(format!("Description:\n{}",&self.group_desc))
            ])).height(Length::FillPortion(1)),
            row![
                button(text("Scan Player").center()).width(Length::Fill).on_press(Message::ScanUser),
                button(text("Scan Group").center()).width(Length::Fill).on_press(Message::ScanGroup),
                button(text("Deep Scan Group").center()).width(Length::Fill).on_press(Message::ScanGroupDeep)
            ]

        ].into()
    }
    fn rcalc_list(&mut self) {
        let playerlist_lock = self.users.try_lock();
        let grouplist_lock = self.groups.try_lock();
        if playerlist_lock.is_err() || grouplist_lock.is_err() {
            return;
        }
        self.playerlist = playerlist_lock.unwrap().values().cloned().collect::<Vec<User>>();
        self.grouplist = grouplist_lock.unwrap().values().cloned().collect::<Vec<Group>>();
        self.order = tally_up_groups(Arc::clone(&self.users));
        self.grouplist.sort_by_key(|p| self.order.get(&p.id).copied().unwrap_or(0));
        self.grouplist.reverse();
    }
    pub fn update(&mut self, message: Message) -> Task<Message> {
        self.rcalc_list();
        match message {
            Message::UserSelected(indx, user) => {
                self.player_name = user.display_name;
                self.player_id = user.user_id;
                self.user_select = Some(indx);
                Task::none()
            }
            Message::GroupSelected(indx, group) => {
                self.group_desc = group.description;
                self.group_id = group.id;
                self.group_select = Some(indx);
                Task::none()
            },
            Message::ScanUser =>{
                println!("scanning user...");
                Task::perform(scan_user(self.playerlist.get(self.user_select.unwrap_or_default()).unwrap().user_id,Arc::clone(&self.groups), Arc::clone(&self.users)),|_| Message::ScanComplete)
            }
            Message::ScanGroup => {
                println!("scanning group...");
                Task::perform(scan_group_without_groups(self.grouplist.get(self.group_select.unwrap_or_default()).unwrap().id, Arc::clone(&self.users)),|_| Message::ScanComplete)
            },
            Message::ScanGroupDeep => {
                println!("scanning group...");
                Task::perform(scan_group(self.grouplist.get(self.group_select.unwrap_or_default()).unwrap().id, Arc::clone(&self.users), Arc::clone(&self.groups)),|_| Message::ScanComplete)
            },
            Message::ScanComplete => {
                println!("done scanning...");
                Task::none()
            },
            Message::Link(url) => {
                webbrowser::open(&url).unwrap();
                Task::none()
            }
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

fn tally_up_groups(users_mutex: Arc<Mutex<HashMap<u64, User>>>) -> HashMap<u64, u64> {
    let users = &mut *users_mutex.blocking_lock();
    users.into_iter().fold(HashMap::new(),|mut acc, (_id, user)| {
        user.groups.iter().for_each(|group| {
            acc.insert(group.clone(), *acc.get(group).unwrap_or(&0)+1);
        });
        acc
    })
}

async fn scan_group(id: u64, users: Arc<Mutex<HashMap<u64, User>>> , groups: Arc<Mutex<HashMap<u64, Group>>>) -> HashSet<u64> {
    roapi::get_members(id,  &mut *users.lock().await, &mut *groups.lock().await).await
}

async fn scan_group_without_groups(id: u64, users: Arc<Mutex<HashMap<u64, User>>>) -> HashSet<u64> {
    roapi::get_members_without_groups(id,  &mut *users.lock().await).await
}

async fn scan_user(id: u64, groups: Arc<Mutex<HashMap<u64, Group>>>, users: Arc<Mutex<HashMap<u64, User>>>) -> HashSet<u64> {
    roapi::get_groups(id, &mut *groups.lock().await, &mut *users.lock().await).await
}
fn main() -> iced::Result {
    application("Ro Scanner", Scanner::update, Scanner::view).theme(Scanner::theme).run()
}
