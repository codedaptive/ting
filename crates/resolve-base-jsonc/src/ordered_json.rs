//! `OrderedJson`: a JSON value whose objects keep the order the file wrote them in.



/// JSON where an object is a list of entries in file order. Resolution depends on that order: the conditions of a
/// package `exports` entry, the keys of `exports`, and equal-specificity `paths` patterns are tried as written, which
/// `serde_json::Value` (sorted keys) loses. A repeated key keeps its first position and its last value, as a JS
/// object does.
#[derive(Debug, Clone, PartialEq)]
pub enum OrderedJson {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<OrderedJson>),
    Object(Vec<(String, OrderedJson)>),
}

impl OrderedJson {
    /// The items of an array value.
    pub fn as_array(&self) -> Option<&[OrderedJson]> {
        match self {
            OrderedJson::Array(items) => Some(items),
            _ => None,
        }
    }
}

impl OrderedJson {
    /// The text of a string value.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            OrderedJson::String(text) => Some(text),
            _ => None,
        }
    }
}

impl OrderedJson {
    /// The entries of an object value, in file order.
    pub fn entries(&self) -> Option<&[(String, OrderedJson)]> {
        match self {
            OrderedJson::Object(entries) => Some(entries),
            _ => None,
        }
    }
}

impl OrderedJson {
    /// The value of an object's key; `None` for a missing key or a value that is not an object.
    pub fn get(&self, key: &str) -> Option<&OrderedJson> {
        self.entries()?
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }
}

impl OrderedJson {
    /// Whether the value is an object.
    pub fn is_object(&self) -> bool {
        matches!(self, OrderedJson::Object(_))
    }
}
