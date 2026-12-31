use config_encryption::{
    ConfigField, EncryptedConfigRecord, EncryptionError, EncryptionKey, EncryptionPolicy, decrypt,
    encrypt,
};

fn key(byte: u8) -> EncryptionKey {
    EncryptionKey::new(&[byte; 32]).unwrap()
}
fn policy(fields: &[&str]) -> EncryptionPolicy {
    EncryptionPolicy {
        sensitive_fields: fields.iter().map(|s| s.to_string()).collect(),
    }
}
fn field(k: &str, v: &str) -> ConfigField {
    ConfigField {
        key: k.into(),
        value: v.into(),
    }
}

#[test]
fn encrypts_sensitive_and_round_trips() {
    let p = policy(&["password"]);
    let k = key(1);
    let input = vec![field("username", "alice"), field("password", "s3cret")];
    let enc = encrypt(&p, &k, &input).unwrap();
    let pw = enc.fields.iter().find(|(k, _)| k == "password").unwrap();
    assert_ne!(pw.1, "s3cret");
    assert!(!pw.1.contains("s3cret"));
    let user = enc.fields.iter().find(|(k, _)| k == "username").unwrap();
    assert_eq!(user.1, "alice");
    let dec = decrypt(&p, &k, &enc).unwrap();
    assert_eq!(dec, input);
}

#[test]
fn decrypt_rejects_wrong_key_tampered_and_invalid() {
    let p = policy(&["password"]);
    let k = key(1);
    let enc = encrypt(&p, &k, &[field("password", "s3cret")]).unwrap();
    let wrong = key(2);
    assert_eq!(
        decrypt(&p, &wrong, &enc),
        Err(EncryptionError::DecryptFailed)
    );

    let mut tampered = enc.clone();
    let v = &mut tampered.fields[0].1;
    let mut bytes = v.as_bytes().to_vec();
    let last = bytes.len() - 1;
    bytes[last] ^= 0x01;
    *v = String::from_utf8_lossy(&bytes).into_owned();
    assert!(decrypt(&p, &k, &tampered).is_err());

    let bad = EncryptedConfigRecord {
        fields: vec![("password".into(), "not-base64!!".into())],
    };
    assert_eq!(decrypt(&p, &k, &bad), Err(EncryptionError::DecryptFailed));
}

#[test]
fn rejects_invalid_policy_and_key() {
    assert_eq!(
        EncryptionKey::new(&[1u8; 31]).unwrap_err(),
        EncryptionError::InvalidConfig
    );
    let empty = policy(&[""]);
    assert_eq!(empty.validate(), Err(EncryptionError::InvalidConfig));
    let dup = policy(&["a", "a"]);
    assert_eq!(dup.validate(), Err(EncryptionError::InvalidConfig));
    let k = key(1);
    assert!(encrypt(&empty, &k, &[field("a", "x")]).is_err());
}

#[test]
fn key_debug_is_redacted() {
    let k = key(7);
    let dbg = format!("{:?}", k);
    assert!(dbg.contains("REDACTED"));
    assert!(!dbg.contains("7"));
}
