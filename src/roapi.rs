use std::collections::{HashMap, HashSet};
use std::fmt::format;

pub struct User {
    name: String,
    display_name: String,
    user_id: u64,
    groups: Option<HashSet<u64>>,
}

impl User {
    pub async fn get_groups(&mut self, groups: &mut HashMap<u64 ,Group>) -> &HashSet<u64> {
        if self.groups.is_some() {
            self.groups.as_ref().unwrap()
        } else {
            self.groups = Some(get_groups(self.user_id, groups).await);
            self.groups.as_ref().unwrap()
        }
    }

    fn add_group(&mut self, group: &u64) {
        self.groups.as_mut().unwrap().insert(group.clone());
    }
}
pub struct Group {
    name: String,
    description: String,
    id: u64,
    members: Option<HashSet<u64>>,
}
impl Group {
    pub async fn get_members(&mut self,users: &mut HashMap<u64 ,User>) -> &HashSet<u64> {
        if self.members.is_some() {
            self.members.as_ref().unwrap()
        } else {
            self.members = Some(get_members(self.id, users).await);
            self.members.as_ref().unwrap()
        }
    }
}

pub async fn get_members(id: u64,users: &mut HashMap<u64 ,User>) -> HashSet<u64> {
    let mut cursor: Option<String> = None;
    let mut members = HashSet::new();
    loop {
        let out = reqwest::get(format!("https://groups.roblox.com/v1/groups/{id}/users?limit=100&cursor={}&sortOrder=Asc",cursor.clone().unwrap_or_default()));
        let data = json::parse(&*out.await.unwrap().text().await.unwrap()).unwrap();
        if data["nextPageCursor"].is_null() {
            break;
        } else {
            cursor = Some(data["nextPageCursor"].to_string());
        }
        for i in data["data"].members() {
            let user_id = i["user"]["userId"].as_u64().unwrap();
            if users.contains_key(&user_id) {
                let _ = users.get_mut(&user_id).unwrap().add_group(&id);
            } else {
                let name = i["user"]["username"].as_str().unwrap();
                let display_name = i["user"]["displayName"].as_str().unwrap();
                let mut groups = HashSet::new();
                groups.insert(id);
                users.insert(user_id,
                             User {
                        name: name.to_string(),
                        display_name: display_name.to_string(),
                        user_id,
                                 groups: Some(groups),
                    }
                );
            }
            members.insert(user_id);
        }
    };
    members
}

pub async fn get_groups(id: u64, groups: &mut HashMap<u64 ,Group>) -> HashSet<u64> {
    let out = reqwest::get(format!("https://groups.roblox.com/v1/users/{id}/groups/roles?includeLocked=true&includeNotificationPreferences=false&discoveryType=0"));
    let data = json::parse(&*out.await.unwrap().text().await.unwrap()).unwrap();
    data["data"].members().map(| v| {
        let id = *(&v["groupId"].as_u64().unwrap().clone());
        if !groups.contains_key(&id) {
            let name = &v["name"].as_str().unwrap();
            let description = &v["description"].as_str().unwrap();
            groups.insert(id, Group {
                name: name.to_string(),
                description: description.to_string(),
                id,
                members: None,
            });
        }
        id
    }).collect()
}