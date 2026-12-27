//! The example document. Replace it with what your app is about.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

impl Priority {
    pub const ALL: [Self; 3] = [Self::Low, Self::Normal, Self::High];

    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Normal => "Normal",
            Self::High => "High",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    /// Identifies the item while the app is open. It is not kept in the file.
    #[serde(skip)]
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub priority: Priority,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checklist {
    pub title: String,
    #[serde(default)]
    pub items: Vec<Item>,
}

/// How much of a checklist is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub done: usize,
    pub total: usize,
}

impl Progress {
    pub fn open(self) -> usize {
        self.total - self.done
    }

    /// From 0 to 1; an empty list is complete.
    pub fn share(self) -> f32 {
        if self.total == 0 {
            1.0
        } else {
            self.done as f32 / self.total as f32
        }
    }
}

impl Checklist {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.into(),
            items: Vec::new(),
        }
    }

    /// Something to look at on the first start.
    pub fn sample() -> Self {
        let mut list = Self::new("Launch plan");
        for (title, done, priority, note) in [
            ("Name the app", true, Priority::High, ""),
            ("Draw an icon", true, Priority::Normal, ""),
            (
                "Replace the example document",
                false,
                Priority::High,
                "It lives in crates/core.",
            ),
            (
                "Pick what to keep from the gallery",
                false,
                Priority::Normal,
                "",
            ),
            ("Write the first release notes", false, Priority::Low, ""),
        ] {
            let id = list.add(title);
            if let Some(item) = list.item_mut(id) {
                item.done = done;
                item.priority = priority;
                item.note = note.into();
            }
        }
        list
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        let mut list: Self = serde_json::from_str(text)?;
        for (id, item) in (1..).zip(&mut list.items) {
            item.id = id;
        }
        Ok(list)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        Ok(serde_json::to_string_pretty(self)? + "\n")
    }

    pub fn item(&self, id: u64) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    pub fn item_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|item| item.id == id)
    }

    /// Append an item and return its id.
    pub fn add(&mut self, title: &str) -> u64 {
        let id = self.items.iter().map(|item| item.id).max().unwrap_or(0) + 1;
        self.items.push(Item {
            id,
            title: title.into(),
            ..Item::default()
        });
        id
    }

    /// Take an item out; returns where it was, to put it back with [`Self::insert`].
    pub fn remove(&mut self, id: u64) -> Option<(usize, Item)> {
        let index = self.items.iter().position(|item| item.id == id)?;
        Some((index, self.items.remove(index)))
    }

    pub fn insert(&mut self, index: usize, mut item: Item) {
        // Its id may be in use again by now.
        if self.item(item.id).is_some() {
            item.id = self.items.iter().map(|item| item.id).max().unwrap_or(0) + 1;
        }
        self.items.insert(index.min(self.items.len()), item);
    }

    pub fn progress(&self) -> Progress {
        Progress {
            done: self.items.iter().filter(|item| item.done).count(),
            total: self.items.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_and_inserting_restores_the_list() {
        let before = Checklist::sample();
        let mut list = before.clone();
        let (index, item) = list.remove(2).unwrap();
        assert_eq!(list.items.len(), before.items.len() - 1);
        list.insert(index, item);
        assert_eq!(list, before);
        assert!(list.remove(99).is_none());
    }

    #[test]
    fn ids_stay_unique_when_a_removed_one_was_reused() {
        let mut list = Checklist::new("A");
        list.add("one");
        let last = list.add("two");
        let (index, item) = list.remove(last).unwrap();
        assert_eq!(list.add("three"), last);
        list.insert(index, item);
        let mut ids: Vec<_> = list.items.iter().map(|item| item.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 3);
    }

    #[test]
    fn progress_counts_what_is_done() {
        let progress = Checklist::sample().progress();
        assert_eq!((progress.done, progress.open()), (2, 3));
        assert_eq!(Checklist::default().progress().share(), 1.0);
    }

    #[test]
    fn json_survives_a_round_trip_and_fills_in_defaults() {
        let list = Checklist::sample();
        assert_eq!(
            Checklist::from_json(&list.to_json().unwrap()).unwrap(),
            list
        );
        let list = Checklist::from_json(r#"{"title": "A", "items": [{"title": "b"}]}"#).unwrap();
        assert_eq!((list.items[0].id, list.items[0].done), (1, false));
        assert!(Checklist::from_json("[]").is_err());
    }
}
