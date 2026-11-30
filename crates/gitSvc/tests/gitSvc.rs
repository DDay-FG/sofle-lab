use std::fs;
use std::path::Path;

fn init_repo(dir: &Path) -> git2::Repository {
    let repo = git2::Repository::init(dir).unwrap();
    {
        let mut cfg = repo.config().unwrap();
        cfg.set_str("user.name", "Test").unwrap();
        cfg.set_str("user.email", "test@example.com").unwrap();
    }
    fs::write(dir.join("a.txt"), "one\n").unwrap();
    fs::write(dir.join("b.txt"), "left alone\n").unwrap();
    {
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("a.txt")).unwrap();
        index.add_path(Path::new("b.txt")).unwrap();
        index.write().unwrap();
        let tree_oid = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_oid).unwrap();
        let sig = repo.signature().unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "init", &tree, &[]).unwrap();
    }
    repo
}

#[test]
fn status_diff_and_selective_commit() {
    let dir = tempfile::tempdir().unwrap();
    let _repo = init_repo(dir.path());

    fs::write(dir.path().join("a.txt"), "one\ntwo\n").unwrap();
    fs::write(dir.path().join("b.txt"), "left alone, changed\n").unwrap();

    let st = git_svc::status(dir.path()).unwrap();
    assert_eq!(st.len(), 2);
    assert!(st.iter().all(|f| f.state == "modified"));

    let diff = git_svc::diff_workdir(dir.path()).unwrap();
    assert!(diff.contains("+two"), "diff was: {diff}");

    let id = git_svc::commit_paths(dir.path(), &["a.txt".into()], "feat: a only").unwrap();
    assert_eq!(id.len(), 7);

    // b.txt stays dirty; a.txt is clean.
    let st = git_svc::status(dir.path()).unwrap();
    assert_eq!(st.len(), 1);
    assert_eq!(st[0].path, "b.txt");
}

#[test]
fn commit_needs_paths_and_push_needs_remote() {
    let dir = tempfile::tempdir().unwrap();
    let _repo = init_repo(dir.path());
    assert!(git_svc::commit_paths(dir.path(), &[], "x").is_err());
    assert!(git_svc::push_head(dir.path()).is_err());
}
