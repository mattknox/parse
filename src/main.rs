use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", content = "data")]
pub enum RedditObject {
    #[serde(rename = "t1")]
    T1(Comment),
    #[serde(rename = "t3")]
    T3(Post),
    #[serde(rename = "Listing")]
    Listing(Listing),
    #[serde(rename = "more")]
    More(MoreData),
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Post {
    pub selftext: Option<String>,
    pub title: Option<String>,
    pub id: Option<String>,
    pub author: Option<String>,
    pub score: Option<i64>,
    pub name: Option<String>,
    // Include other fields as necessary
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Comment {
    pub id: Option<String>,
    pub author: Option<String>,
    pub replies: Option<Replies>,
    pub body: Option<String>,
    pub score: Option<i64>,
    pub parent_id: Option<String>,
    pub name: Option<String>,
    // Include other fields as necessary
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Replies {
    Empty(String),              // When "replies" is an empty string
    Listing(Box<RedditObject>), // When "replies" contains a Listing
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Listing {
    pub children: Vec<RedditObject>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MoreData {
    pub id: Option<String>,
    pub children: Option<Vec<String>>,
    pub parent_id: Option<String>,
    pub name: Option<String>,
    // Include other fields as necessary
}

fn main() {
    let json_data = r#"
    [
        {
            "kind": "Listing",
            "data": {
                "children": [
                    {
                        "kind": "t3",
                        "data": {
                            "selftext": "Star Wars and the MCU (superheroes in general real",
                            "title": "What nerdy thing are you into that you got your ki",
                            "id": "1cc1nzl",
                            "author": "chesterforbes",
                            "score": 118,
                            "name": "t3_1cc1nzl"
                        }
                    }
                ]
            }
        },
        {
            "kind": "Listing",
            "data": {
                "children": [
                    {
                        "kind": "t1",
                        "data": {
                            "id": "l1281qz",
                            "author": "Mundane_Reality8461",
                            "replies": {
                                "kind": "Listing",
                                "data": {
                                    "children": [
                                        {
                                            "kind": "t1",
                                            "data": {
                                                "id": "l12ak1a",
                                                "author": "NeoToronto",
                                                "replies": "",
                                                "body": "I found some great books that covered movies 3-6 a",
                                                "score": 24,
                                                "parent_id": "t1_l1281qz",
                                                "name": "t1_l12ak1a"
                                            }
                                        }
                                    ]
                                }
                            },
                            "body": "I keep trying but they’re not biting",
                            "score": 124,
                            "parent_id": "t3_1cc1nzl",
                            "name": "t1_l1281qz"
                        }
                    }
                ]
            }
        }
    ]
    "#;

    let reddit_objects: Vec<RedditObject> = serde_json::from_str(json_data).unwrap();

    for obj in reddit_objects {
        println!("{:#?}", obj);
    }
}
