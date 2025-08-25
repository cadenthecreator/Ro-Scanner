use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::{Display, Formatter};
use std::sync::Arc;
use iced::advanced::image::{Handle, Image};
use tokio::sync::Mutex;

#[derive(Eq, PartialEq, Clone, Debug, Hash)]
pub struct User {
    pub name: String,
    pub display_name: String,
    pub user_id: u64,
    pub groups: BTreeSet<u64>,
}

impl Display for User {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.display_name)
    }
}

impl User {
    pub async fn get_groups(&mut self, groups: &mut HashMap<u64 ,Group>, users: &mut HashMap<u64 ,User>) -> &BTreeSet<u64> {
        if !self.groups.is_empty() {
            &self.groups
        } else {
            self.groups = get_groups(self.user_id, groups, users, Arc::new(Default::default())).await.iter().cloned().collect();
            &self.groups
        }
    }

    fn add_group(&mut self, group: &u64) {
        self.groups.insert(*group);
    }
}
#[derive(Clone, PartialEq, Eq, Debug, Hash)]
pub struct Group {
    pub name: String,
    pub description: String,
    pub id: u64,
    pub members: BTreeSet<u64>,
}

impl Display for Group {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
impl Group {
    pub async fn get_members(&mut self, groups: &mut HashMap<u64 ,Group>, users: &mut HashMap<u64 ,User>) -> &BTreeSet<u64> {
        if !self.members.is_empty() {
            &self.members
        } else {
            self.members = get_members(self.id, users, groups, Arc::new(Default::default())).await.iter().cloned().collect();
            &self.members
        }
    }
}

pub async fn get_members(
    id: u64,
    users: &mut HashMap<u64, User>,
    groups: &mut HashMap<u64, Group>,
    load_msg: Arc<Mutex<Option<String>>>
) -> HashSet<u64> {
    let mut cursor: Option<String> = None;
    let mut members = HashSet::new();
    loop {
        let out = reqwest::get(format!(
            "https://groups.roblox.com/v1/groups/{id}/users?limit=100&cursor={}&sortOrder=Asc",
            cursor.clone().unwrap_or_default()
        ));
        let data = json::parse(&out.await.unwrap().text().await.unwrap()).unwrap();
        if data["nextPageCursor"].is_null() {
            break;
        } else {
            cursor = Some(data["nextPageCursor"].to_string());
        }

        for i in data["data"].members() {
            let user_id = i["user"]["userId"].as_u64().unwrap();
            let name = i["user"]["username"].as_str().unwrap();
            let display_name = i["user"]["displayName"].as_str().unwrap();
            *load_msg.lock().await = Some(format!("looking at {display_name} - {user_id}"));
            if !users.contains_key(&user_id) {
                println!("looking at {display_name}'s groups");
                let groups_set = get_groups(user_id, groups, users, Arc::clone(&load_msg)).await;
                users.insert(
                    user_id,
                    User {
                        name: name.to_string(),
                        display_name: display_name.to_string(),
                        user_id,
                        groups: groups_set.iter().cloned().collect(),
                    },
                );
            } else {
                users
                    .get_mut(&user_id)
                    .unwrap()
                    .add_group(&id);
            }
            members.insert(user_id);
        }
    }
    members
}


pub async fn get_members_without_groups(id: u64, users: &mut HashMap<u64 ,User>, load_msg: Arc<Mutex<Option<String>>>) -> HashSet<u64> {
    let mut cursor: Option<String> = None;
    let mut members = HashSet::new();
    loop {
        let out = reqwest::get(format!("https://groups.roblox.com/v1/groups/{id}/users?limit=100&cursor={}&sortOrder=Asc",cursor.clone().unwrap_or_default()));
        let data = json::parse(&out.await.unwrap().text().await.unwrap()).unwrap();
        if data["nextPageCursor"].is_null() {
            break;
        } else {
            cursor = Some(data["nextPageCursor"].to_string());
        }
        for i in data["data"].members() {
            let user_id = i["user"]["userId"].as_u64().unwrap();
            if let std::collections::hash_map::Entry::Vacant(e) = users.entry(user_id) {
                let name = i["user"]["username"].as_str().unwrap();
                let display_name = i["user"]["displayName"].as_str().unwrap();
                *load_msg.lock().await = Some(format!("looking at {display_name} - {user_id}"));
                let mut groups = HashSet::new();
                groups.insert(id);
                e.insert(User {
                    name: name.to_string(),
                    display_name: display_name.to_string(),
                    user_id,
                    groups: groups.iter().cloned().collect(),
                });
            } else {
                users.get_mut(&user_id).unwrap().add_group(&id);
            }
            members.insert(user_id);
        }
    };
    members
}

pub async fn get_groups(id: u64, groups: &mut HashMap<u64 ,Group>, users: &mut HashMap<u64, User>, load_msg: Arc<Mutex<Option<String>>>) -> HashSet<u64> {
    *load_msg.lock().await = Some(format!("Getting groups for {}", users.get(&id).unwrap_or(&User {
        name: "".to_string(),
        display_name: id.to_string(),
        user_id: 0,
        groups: Default::default(),
    })));
    let out = reqwest::get(format!("https://groups.roblox.com/v1/users/{id}/groups/roles?includeLocked=true&includeNotificationPreferences=false&discoveryType=0"));
    let data = json::parse(&out.await.unwrap().text().await.unwrap()).unwrap();
    data["data"].members().filter_map(| v| {
        if !v["group"].is_null() && v["group"]["memberCount"].as_u64().unwrap() < 4000 {
            let group_id = v["group"]["id"].as_u64().unwrap();
            groups.entry(group_id).or_insert_with(|| {
                let name = v["group"]["name"].as_str().unwrap();
                let description = v["group"]["description"].as_str().unwrap();
                println!("Adding group {name} - {group_id}");
                let mut members = BTreeSet::new();
                members.insert(id);

                Group {
                    name: name.to_string(),
                    description: description.to_string(),
                    id: group_id,
                    members,
                }
            });
            if let Some(user) = users.get_mut(&id) {
                user.add_group(&group_id);
            }

            Some(group_id)
        } else {
            None
        }
    }).collect()
}

pub async fn get_thumbnail(id: u64, thumbnails: &mut HashMap<u64, Handle>) -> Handle {
    if let std::collections::hash_map::Entry::Vacant(e) = thumbnails.entry(id) {
        let req = reqwest::get(format!("https://thumbnails.roblox.com/v1/users/avatar?userIds={id}&size=140x140&format=Png&isCircular=false"));
        let data = json::parse(&req.await.unwrap().text().await.unwrap()).unwrap();
        if !data["data"].is_null() && !data["data"][0].is_null() {
            let thumbnail_req = reqwest::get(data["data"][0]["imageUrl"].as_str().unwrap()).await;
            if let Ok(thumbnail) = thumbnail_req {
                e.insert(Handle::from_bytes(thumbnail.bytes().await.unwrap()));
            }
        }
    }
    thumbnails.get(&id).unwrap_or(&Handle::from_path("error.png")).clone()
}