use crate::{
    git::{Ref, Repository, SortCommit},
    test_support::git::GitRepository,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn hidden_refs_drop_matching_refs_and_the_commits_only_they_reach() -> TestResult {
    let dir = tempfile::tempdir()?;
    let git = GitRepository::new(dir.path());
    git.init();
    git.commit("base", "2024-01-01");
    git.checkout_b("bugs/one");
    git.commit("hidden", "2024-01-02");
    git.checkout("master");
    git.checkout_b("feature");
    git.commit("shown", "2024-01-03");

    let repository = Repository::load(
        dir.path(),
        SortCommit::Chronological,
        None,
        true,
        &["bugs/*".into()],
    )?;

    let subjects: Vec<_> = repository
        .all_commits()
        .iter()
        .map(|c| c.subject.as_str())
        .collect();
    assert_eq!(subjects, ["shown", "base"]);
    let mut ref_names: Vec<_> = repository.all_refs().into_iter().map(Ref::name).collect();
    ref_names.sort();
    assert_eq!(ref_names, ["feature", "master"]);

    Ok(())
}
