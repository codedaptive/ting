const MODEL: &str = r#"pub struct Item;

impl Item {
    pub fn price(&self) -> u32 {
        0
    }
}

pub struct Key;

impl Key {
    pub fn label(&self) {}
}

// Same-file namesakes, which a guess by name alone may take.
pub struct Decoy;

impl Decoy {
    pub fn price(&self) -> u32 {
        0
    }
    pub fn label(&self) {}
}

pub struct Store {
    pub items: Vec<Item>,
    pub index: std::collections::HashMap<Key, Item>,
    pub pair: (Key, Item),
}

impl Store {
    pub fn all(&self) -> impl Iterator<Item = &Item> {
        self.items.iter()
    }
    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price();
        }
        sum
    }
    pub fn entries(&self) {
        for (key, item) in &self.index {
            key.label();
            item.price();
        }
    }
    pub fn numbered(&self) {
        for (i, item) in self.items.iter().enumerate() {
            item.price();
        }
    }
    pub fn keys(&self) {
        for key in self.index.keys() {
            key.label();
        }
    }
    pub fn walk(&self) {
        for item in self.all() {
            item.price();
        }
    }
    pub fn split(&self) {
        let (key, item) = &self.pair;
        key.label();
        item.price();
    }
}

fn make_pair() -> (Key, Item) {
    (Key, Item)
}

pub fn unpack() {
    let (key, item) = make_pair();
    key.label();
    item.price();
}

pub fn shadowed(store: Store, item: Decoy) {
    item.label();
    for item in store.index.values() {
        item.price();
    }
}
"#;
