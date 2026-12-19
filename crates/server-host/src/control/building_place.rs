use serde_json::Value;

pub(super) fn building_place(reply: &Value) -> Option<Option<u32>> {
    let result = &reply["result"];
    (reply["routed"] == true && result["building"] == true)
        .then(|| result["queuePlace"].as_u64().and_then(|place| u32::try_from(place).ok()))
}
