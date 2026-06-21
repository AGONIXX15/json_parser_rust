#[derive(PartialEq, Debug)]
pub enum JsonNode {
    ArrayValues(Vec<JsonNode>),
    Number(String),
    String(String),
    JsonObject(Vec<(String, JsonNode)>),
}
