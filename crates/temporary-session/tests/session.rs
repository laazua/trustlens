use temporary_session::{SessionError, SessionMode, SessionState};

#[test]
fn temporary_session_clears_on_close() {
    let mut s = SessionState::new("s1", SessionMode::Temporary).unwrap();
    s.put("token".into(), "abc".into()).unwrap();
    assert_eq!(s.get("token").unwrap(), Some("abc"));
    assert!(!s.closed);
    s.close();
    assert!(s.closed);
    assert!(s.data.is_empty());
    assert_eq!(s.get("token"), Err(SessionError::Closed));
}

#[test]
fn temporary_session_persist_denied() {
    let s = SessionState::new("s2", SessionMode::Temporary).unwrap();
    assert_eq!(s.persist(), Err(SessionError::PersistenceDenied));
}

#[test]
fn persistent_session_persist_denied_in_this_slice() {
    let s = SessionState::new("s3", SessionMode::Persistent).unwrap();
    assert_eq!(s.persist(), Err(SessionError::PersistenceDenied));
}

#[test]
fn rejects_empty_id_and_closed_writes() {
    assert_eq!(
        SessionState::new("".to_string(), SessionMode::Temporary),
        Err(SessionError::Invalid)
    );
    let mut s = SessionState::new("s4", SessionMode::Temporary).unwrap();
    s.close();
    assert_eq!(s.put("k".into(), "v".into()), Err(SessionError::Closed));
    assert_eq!(s.get("k"), Err(SessionError::Closed));
}
