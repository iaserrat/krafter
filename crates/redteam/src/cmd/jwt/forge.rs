use super::parse;

pub struct Forged {
    pub header_b64: String,
    pub payload_b64: String,
    pub header_str: String,
    pub signing_input: String,
}

pub fn forge(jwt: &parse::Jwt, set: &[(&str, &str)]) -> Forged {
    let mut header = jwt.header_json.clone();
    if let Some(obj) = header.as_object_mut() {
        for &(k, v) in set {
            obj.insert(k.to_string(), serde_json::Value::from(v));
        }
    }
    let header_str = serde_json::to_string(&header).unwrap();
    let header_b64 = parse::encode_part(header_str.as_bytes());
    let payload_b64 = parse::encode_part(&jwt.payload);
    let signing_input = format!("{header_b64}.{payload_b64}");
    Forged {
        header_b64,
        payload_b64,
        header_str,
        signing_input,
    }
}
