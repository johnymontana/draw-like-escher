use super::*;

fn fixture() -> Result<(tempfile::TempDir, Stores)> {
    let dir = tempfile::tempdir()?;
    let issues = dir.path().join("issues");
    let seed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../project-tracking/initial-backlog.rl");
    ensure!(
        Command::new("relate")
            .arg("clone")
            .arg(seed)
            .arg(&issues)
            .status()?
            .success(),
        "Could not clone the project fixture"
    );
    let stores = Stores {
        issues,
        adrs: dir.path().join("decisions"),
        actor: "local tester".into(),
        client: "test".into(),
    };
    Ok((dir, stores))
}

fn transition(issue: &Issue, action: IssueAction) -> Change {
    Change::Issue {
        issue: issue.clone(),
        action,
        note: "Verified on a disposable fixture".into(),
        work_ref: "fixture-result".into(),
        priority: 2,
    }
}

#[test]
fn agent_claims_stay_guarded_and_daily_samples_update() -> Result<()> {
    let (_dir, stores) = fixture()?;
    let board = stores.load();
    let ready = board.issue("I-native-shell").unwrap();
    let blocked = board.issue("I-lesson-engine").unwrap();
    assert!(board.ready(ready));
    assert!(!board.ready(blocked));
    assert!(
        stores
            .apply(transition(blocked, IssueAction::Claim))
            .is_err()
    );
    stores.apply(transition(ready, IssueAction::Claim))?;
    assert!(stores.apply(transition(ready, IssueAction::Claim)).is_err());

    let current = stores.load();
    let claimed = current.issue(&ready.id).unwrap();
    assert!(stores.owns(claimed));
    let mut other_client = stores.clone();
    other_client.client = "another-client".into();
    assert!(
        other_client
            .apply(transition(claimed, IssueAction::Complete))
            .is_err()
    );
    stores.apply(transition(claimed, IssueAction::Complete))?;
    let finished = stores.load();
    assert_eq!(finished.remaining() + 1, board.remaining());
    assert_eq!(
        finished.samples.last().unwrap().remaining,
        finished.remaining()
    );
    assert_eq!(
        finished.samples.iter().filter(|s| s.day == today()).count(),
        1
    );
    Ok(())
}

#[test]
fn membership_and_dependency_edits_remain_consistent() -> Result<()> {
    let (_dir, stores) = fixture()?;
    let before = stores.load();
    let issue = before.issue("I-lesson-engine").unwrap().clone();
    let update = || Change::Definition {
        original: issue.clone(),
        old_milestone: "M-session".into(),
        title: "Updated engine".into(),
        scope: issue.scope.clone(),
        acceptance: issue.acceptance.clone(),
        milestone: "M-core".into(),
    };
    stores.apply(update())?;
    assert!(stores.apply(update()).is_err());
    let after = stores.load();
    assert_eq!(after.membership[&issue.id], "M-core");
    assert_eq!(after.issue(&issue.id).unwrap().title, "Updated engine");
    assert!(
        stores
            .apply(Change::Dependency {
                id: "I-native-shell".into(),
                other: issue.id,
                add: true,
            })
            .is_err()
    );
    Ok(())
}

#[test]
fn decisions_round_trip_through_the_markdown_vault() -> Result<()> {
    let (_dir, stores) = fixture()?;
    assert!(!stores.adrs.exists());
    assert!(stores.load().decisions.is_empty());
    for title in ["Original", "Replacement"] {
        stores.apply(Change::Proposal {
            original: None,
            title: title.into(),
            body: "## Context\n\nA local fixture.".into(),
            issues: "I-native-shell".into(),
        })?;
    }
    let (drafts, _) = stores.decisions()?;
    let old = drafts.iter().find(|d| d.title == "Original").unwrap();
    let replacement = drafts.iter().find(|d| d.title == "Replacement").unwrap();
    for (proposal, supersedes) in [(old, ""), (replacement, old.name.as_str())] {
        stores.apply(Change::Decide {
            proposal: proposal.clone(),
            accept: true,
            supersedes: supersedes.into(),
            reference: "review fixture".into(),
        })?;
    }
    let board = stores.load();
    assert_eq!(board.decision_edges.len(), 1);
    assert_eq!(board.decision_edges[0].source, replacement.name);
    assert_eq!(board.decision_edges[0].target, old.name);
    assert_eq!(
        board
            .decisions
            .iter()
            .find(|d| d.name == old.name)
            .unwrap()
            .status,
        "superseded"
    );
    let note = fs::read_to_string(
        stores
            .adrs
            .join("ADR")
            .join(format!("{}.md", replacement.name)),
    )?;
    assert!(note.contains(&format!("[[ADR/{}]]", old.name)));
    Ok(())
}
