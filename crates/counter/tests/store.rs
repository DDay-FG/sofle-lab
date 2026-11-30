use counter::Store;

#[test]
fn bump_flush_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("counts.db");
    {
        let mut s = Store::open(&db).unwrap();
        s.bump(100, "sofle", "com.apple.Terminal", 4);
        s.bump(100, "sofle", "com.apple.Terminal", 4);
        s.bump(100, "sofle", "com.google.Chrome", 4);
        assert_eq!(s.pending_len(), 2);
        s.flush(6000, "running").unwrap();
        assert_eq!(s.pending_len(), 0);
        assert_eq!(s.total().unwrap(), 3);
        assert_eq!(s.heartbeat().unwrap(), Some((6000, "running".into())));
    }
    {
        // Rows survive reopen; a second flush merges into the same row.
        let mut s = Store::open(&db).unwrap();
        assert_eq!(s.total().unwrap(), 3);
        s.bump(100, "sofle", "com.apple.Terminal", 4);
        s.flush(6060, "running").unwrap();
        assert_eq!(s.total().unwrap(), 4);
        assert_eq!(s.total_since(50).unwrap(), 4);
        assert_eq!(s.total_since(101).unwrap(), 0);
        assert_eq!(s.heartbeat().unwrap(), Some((6060, "running".into())));
    }
}

#[test]
fn awaiting_permission_state_lands_in_heartbeat() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = Store::open(&dir.path().join("c.db")).unwrap();
    s.flush(1, "awaitingPermission").unwrap();
    assert_eq!(s.heartbeat().unwrap().unwrap().1, "awaitingPermission");
}
