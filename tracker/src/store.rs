use crate::model::*;
use anyhow::{Context, Result, anyhow, bail, ensure};
use chrono::Utc;
use directories::ProjectDirs;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
use uuid::Uuid;

#[derive(Clone)]
pub struct Stores {
    pub issues: PathBuf,
    pub adrs: PathBuf,
    pub actor: String,
    client: String,
}

fn client_id() -> Result<String> {
    let dirs = ProjectDirs::from("", "Drawing Studio", "Project Desk")
        .context("Cannot locate the local application data directory")?;
    let dir = dirs.data_local_dir();
    fs::create_dir_all(dir)?;
    let path = dir.join("client-id");
    if !path.exists() {
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        write!(file, "{}", Uuid::new_v4())?;
        file.as_file().sync_all()?;
        if let Err(e) = file.persist_noclobber(&path) {
            if e.error.kind() != std::io::ErrorKind::AlreadyExists {
                return Err(e.error.into());
            }
        }
    }
    let id = fs::read_to_string(path)?;
    Ok(Uuid::parse_str(id.trim())?.to_string())
}

impl Stores {
    pub fn locate() -> Result<Self> {
        let mut args = env::args_os().skip(1);
        let root = match args.next() {
            Some(flag) if flag == "--project" => PathBuf::from(
                args.next()
                    .context("Supply a project directory after --project")?,
            )
            .canonicalize()?,
            Some(_) => bail!("Usage: project-desk [--project DIRECTORY]"),
            None => {
                let cwd = env::current_dir()?;
                cwd.ancestors()
                    .find(|p| p.join("AGENTS.md").is_file())
                    .map(Path::to_owned)
                    .unwrap_or_else(|| {
                        Path::new(env!("CARGO_MANIFEST_DIR"))
                            .parent()
                            .unwrap()
                            .to_owned()
                    })
            }
        };
        ensure!(
            args.next().is_none(),
            "Usage: project-desk [--project DIRECTORY]"
        );
        Ok(Self {
            issues: env::var_os("DLE_ISSUES")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join(".studio-state/issues")),
            adrs: env::var_os("DLE_ADRS")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("docs/decisions")),
            actor: env::var("DLE_ACTOR")
                .or_else(|_| env::var("USER"))
                .unwrap_or_else(|_| "project-desk".into()),
            client: client_id()?,
        })
    }

    pub fn owns(&self, issue: &Issue) -> bool {
        issue.claim.starts_with(&format!("desk-{}-", self.client)) && issue.owner == self.actor
    }

    pub fn load(&self) -> Board {
        let mut board = Board::default();
        if let Err(error) = self.load_issues(&mut board) {
            board
                .warnings
                .push(format!("Cannot load issue tracker: {error:#}"));
        }
        if self.adrs.exists() {
            match self.decisions() {
                Ok((notes, links)) => {
                    board.decisions = notes;
                    board.decision_edges = links;
                }
                Err(error) => board
                    .warnings
                    .push(format!("Cannot load ADR vault: {error:#}")),
            }
        }
        board
    }

    fn load_issues(&self, board: &mut Board) -> Result<()> {
        ensure!(
            self.issues.is_dir(),
            "Issue directory does not exist: {}",
            self.issues.display()
        );
        let mut sets = run(&self.issues, false, true, READ_BOARD, json!({}))?.into_iter();
        board.issues = records(sets.next(), "issue")?;
        board.milestones = records(sets.next(), "milestone")?;
        board.edges = rows(sets.next())?;
        for member in rows::<Membership>(sets.next())? {
            board.membership.insert(member.issue, member.milestone);
        }
        board.samples = rows(sets.next())?;
        board.issues_loaded = true;
        if board.issues.is_empty() && board.milestones.is_empty() {
            return Ok(());
        }
        let day = today();
        let observed = Sample {
            day,
            remaining: board.remaining(),
        };
        if board.samples.last() != Some(&observed) {
            // Count again under the writer lock, so a concurrent agent's update is visible.
            match run(
                &self.issues,
                false,
                false,
                SAMPLE,
                json!({"day": observed.day}),
            )
            .and_then(|mut sets| rows::<Sample>(sets.pop()))
            {
                Ok(samples) => {
                    board.samples.retain(|s| s.day != observed.day);
                    board.samples.extend(samples);
                }
                Err(err) => board
                    .warnings
                    .push(format!("Could not record today's burndown sample: {err}")),
            }
        }
        Ok(())
    }

    fn decisions(&self) -> Result<(Vec<Decision>, Vec<Edge>)> {
        // A fresh Git checkout has notes but no local manifest. A writable open imports them.
        let initialized = [".relate", ".cypherlite"]
            .iter()
            .any(|name| self.adrs.join(name).join("manifest.json").is_file());
        let mut sets = run(&self.adrs, true, initialized, READ_ADRS, json!({}))?.into_iter();
        Ok((records(sets.next(), "decision")?, rows(sets.next())?))
    }

    pub fn apply(&self, edit: Change) -> Result<()> {
        let mut adr = false;
        let (query, params) = match edit {
            Change::Issue {
                issue: i,
                action,
                note,
                work_ref,
                priority,
            } => {
                let owned = self.owns(&i);
                let mut p = json!({"id": i.id, "old": i.status, "claim": i.claim, "old_note": i.note,
                    "old_ref": i.work_ref, "old_priority": i.priority, "note": note, "work": work_ref,
                    "priority": priority, "actor": self.actor});
                ensure!((1..=3).contains(&priority), "Priority must be 1, 2 or 3");
                let query = match action {
                    IssueAction::Claim => {
                        ensure!(
                            !work_ref.is_empty(),
                            "Enter the branch or work reference for this claim"
                        );
                        p["new_claim"] = json!(format!("desk-{}-{}", self.client, Uuid::new_v4()));
                        CLAIM
                    }
                    IssueAction::Save => {
                        ensure!(
                            i.claim.is_empty() || owned,
                            "The active claim belongs to another session"
                        );
                        EDIT_ISSUE
                    }
                    IssueAction::Publish => {
                        ensure!(i.status == "draft", "Only a draft can be published");
                        PUBLISH
                    }
                    IssueAction::Resume => {
                        ensure!(
                            i.status == "waiting" && !note.is_empty(),
                            "Enter the resolution before resuming"
                        );
                        p["next"] = json!("open");
                        TRANSITION
                    }
                    IssueAction::Park | IssueAction::Release | IssueAction::Complete => {
                        ensure!(
                            owned && i.status == "in_progress",
                            "This client must own the active claim"
                        );
                        ensure!(
                            !note.is_empty(),
                            "Enter the handoff, wake-up condition or verification evidence"
                        );
                        if action == IssueAction::Complete {
                            ensure!(
                                !work_ref.is_empty(),
                                "Enter the integrated result reference"
                            );
                        }
                        p["next"] = json!(match action {
                            IssueAction::Park => "waiting",
                            IssueAction::Release => "open",
                            _ => "done",
                        });
                        TRANSITION
                    }
                };
                (query, p)
            }
            Change::Dependency { id, other, add } => {
                ensure!(
                    id != other && !other.is_empty(),
                    "Choose a different prerequisite issue ID"
                );
                (
                    if add { ADD_DEP } else { REMOVE_DEP },
                    json!({"id": id, "other": other}),
                )
            }
            Change::Definition {
                original,
                old_milestone,
                title,
                scope,
                acceptance,
                milestone,
            } => {
                ensure!(
                    original.claim.is_empty() || self.owns(&original),
                    "The active claim belongs to another session"
                );
                ensure!(
                    !title.is_empty() && !scope.is_empty() && !acceptance.is_empty(),
                    "Enter the issue title, scope and acceptance criteria"
                );
                (
                    EDIT_DEFINITION,
                    json!({"id": original.id, "status": original.status, "claim": original.claim,
                    "old_title": original.title, "old_scope": original.scope, "old_acceptance": original.acceptance,
                    "old_milestone": old_milestone, "title": title, "scope": scope, "acceptance": acceptance, "milestone": milestone}),
                )
            }
            Change::DraftIssue {
                title,
                scope,
                acceptance,
                milestone,
            } => {
                ensure!(
                    !title.is_empty() && !scope.is_empty() && !acceptance.is_empty(),
                    "Enter a title, scope and acceptance criteria"
                );
                (
                    DRAFT_ISSUE,
                    json!({"id": format!("I-{}", Uuid::new_v4()), "title": title, "scope": scope, "acceptance": acceptance, "milestone": milestone}),
                )
            }
            Change::Milestone { old, title, exit } => {
                ensure!(
                    !title.is_empty() && !exit.is_empty(),
                    "Enter a milestone title and exit test"
                );
                (
                    EDIT_MILESTONE,
                    json!({"id": old.id, "old_title": old.title, "old_exit": old.exit_test, "title": title, "exit": exit}),
                )
            }
            Change::Proposal {
                original,
                title,
                body,
                issues,
            } => {
                ensure!(
                    !title.is_empty() && !body.is_empty(),
                    "Enter a decision title and Markdown body"
                );
                adr = true;
                let mut ids = issues
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>();
                ids.sort_unstable();
                ids.dedup();
                if !ids.is_empty() {
                    let sets = run(&self.issues, false, true, LOOKUP_IDS, json!({"ids": ids}))?;
                    ensure!(
                        sets[0].len() == ids.len(),
                        "One or more linked issue IDs do not exist"
                    );
                }
                let mut p = json!({"title": title, "body": body, "issues": ids, "day": today()});
                if let Some(old) = original {
                    p["name"] = json!(old.name);
                    p["old_title"] = json!(old.title);
                    p["old_body"] = json!(old.body);
                    p["old_issues"] = json!(old.issue_ids);
                    (EDIT_ADR, p)
                } else {
                    fs::create_dir_all(&self.adrs)?;
                    p["name"] = json!(format!("ADR-{}", Uuid::new_v4()));
                    (NEW_ADR, p)
                }
            }
            Change::Decide {
                proposal,
                accept,
                supersedes,
                reference,
            } => {
                ensure!(
                    !reference.is_empty(),
                    "Enter the review or decision evidence"
                );
                ensure!(
                    accept || supersedes.is_empty(),
                    "Only an accepted replacement can supersede a decision"
                );
                adr = true;
                let p = json!({"name": proposal.name, "old_title": proposal.title, "old_body": proposal.body,
                    "old_issues": proposal.issue_ids, "ref": reference, "actor": self.actor, "day": today(),
                    "status": if accept {"accepted"} else {"rejected"}, "older": supersedes});
                (
                    if supersedes.is_empty() {
                        DECIDE
                    } else {
                        SUPERSEDE
                    },
                    p,
                )
            }
        };
        let path = if adr { &self.adrs } else { &self.issues };
        ensure!(
            path.is_dir(),
            "Database directory is missing: {}",
            path.display()
        );
        let result = run(path, adr, false, query, params)?;
        ensure!(
            result.len() == 1 && result[0].len() == 1,
            "No change was applied. Refresh and check the status, claim, prerequisites and target IDs."
        );
        Ok(())
    }
}

pub fn today() -> String {
    Utc::now().date_naive().to_string()
}

#[derive(Clone, Copy, PartialEq)]
pub enum IssueAction {
    Save,
    Claim,
    Publish,
    Park,
    Release,
    Complete,
    Resume,
}

pub enum Change {
    Issue {
        issue: Issue,
        action: IssueAction,
        note: String,
        work_ref: String,
        priority: i64,
    },
    Dependency {
        id: String,
        other: String,
        add: bool,
    },
    Definition {
        original: Issue,
        old_milestone: String,
        title: String,
        scope: String,
        acceptance: String,
        milestone: String,
    },
    DraftIssue {
        title: String,
        scope: String,
        acceptance: String,
        milestone: String,
    },
    Milestone {
        old: Milestone,
        title: String,
        exit: String,
    },
    Proposal {
        original: Option<Decision>,
        title: String,
        body: String,
        issues: String,
    },
    Decide {
        proposal: Decision,
        accept: bool,
        supersedes: String,
        reference: String,
    },
}

#[derive(Deserialize)]
struct Membership {
    issue: String,
    milestone: String,
}
#[derive(Deserialize)]
struct Envelope {
    rows: Vec<Value>,
    truncated: bool,
}

fn rows<T: DeserializeOwned>(set: Option<Vec<Value>>) -> Result<Vec<T>> {
    set.context("Missing result set")?
        .into_iter()
        .map(|row| Ok(serde_json::from_value(row)?))
        .collect()
}
fn records<T: DeserializeOwned>(set: Option<Vec<Value>>, key: &str) -> Result<Vec<T>> {
    set.context("Missing result set")?
        .into_iter()
        .map(|mut row| {
            Ok(serde_json::from_value(
                row.get_mut(key).context("Missing record column")?.take(),
            )?)
        })
        .collect()
}

fn run(
    path: &Path,
    markdown: bool,
    read: bool,
    query: &str,
    params: Value,
) -> Result<Vec<Vec<Value>>> {
    let mut cmd = Command::new("relate");
    cmd.arg("query").arg("--database").arg(path).args([
        "--mode",
        "envelope",
        "--max-rows",
        "0",
        "--timeout",
        "15s",
    ]);
    if read {
        cmd.arg("--read-only");
    }
    if markdown {
        cmd.args(["--snapshot-format", "markdown"]);
    }
    for (key, value) in params.as_object().context("Invalid query parameters")? {
        cmd.arg("--param").arg(format!("{key}={value}"));
    }
    let output = cmd
        .arg(query)
        .output()
        .context("Could not start relate. Install Relate 1.5 or put its executable on PATH")?;
    if !output.status.success() {
        let message = format!(
            "{} {}",
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout)
        );
        if output.status.code() == Some(5) {
            bail!("Database busy or changed. Refresh and retry.");
        }
        bail!("{}", message.trim());
    }
    String::from_utf8(output.stdout)?
        .lines()
        .map(|line| {
            let env: Envelope =
                serde_json::from_str(line).map_err(|e| anyhow!("Invalid Relate result: {e}"))?;
            ensure!(!env.truncated, "Relate truncated a result");
            Ok(env.rows)
        })
        .collect()
}

const READ_BOARD: &str = r#"MATCH (i:Issue) RETURN properties(i) AS issue ORDER BY i.priority, i.id;
MATCH (m:Milestone) RETURN properties(m) AS milestone ORDER BY m.sequence, m.id;
MATCH (i:Issue)-[r]->(p:Issue) RETURN i.id AS source, p.id AS target, type(r) AS kind;
MATCH (i:Issue)-[:IN_MILESTONE]->(m:Milestone) RETURN i.id AS issue, m.id AS milestone;
MATCH (s:BurndownDay) RETURN s.day AS day, s.remaining AS remaining ORDER BY day"#;
const SAMPLE: &str = r#"MATCH (i:Issue) WHERE NOT i.status IN ['cancelled','done']
WITH count(i) AS n MERGE (s:BurndownDay {day:$day}) SET s.remaining=n
RETURN s.day AS day, s.remaining AS remaining"#;
const READ_ADRS: &str = r#"MATCH (a:ADR) RETURN properties(a) AS decision ORDER BY a.name;
MATCH (a:ADR)-[r]->(b:ADR) RETURN a.name AS source,b.name AS target,type(r) AS kind"#;
const LOOKUP_IDS: &str = r#"MATCH (i:Issue) WHERE i.id IN $ids RETURN i.id AS id"#;

const CLAIM: &str = r#"MATCH (i:Issue {id:$id}) WHERE i.status='open' AND i.claim IS NULL
AND coalesce(i.note,'')=$old_note AND coalesce(i.work_ref,'')=$old_ref AND coalesce(i.priority,0)=$old_priority
AND NOT EXISTS { MATCH (i)-[:DEPENDS_ON]->(p:Issue) WHERE p.status <> 'done' }
SET i.status='in_progress', i.owner=$actor, i.claim=$new_claim, i.work_ref=$work, i.note=$note, i.priority=$priority RETURN i.id"#;
const EDIT_ISSUE: &str = r#"MATCH (i:Issue {id:$id}) WHERE i.status=$old AND coalesce(i.claim,'')=$claim
AND coalesce(i.note,'')=$old_note AND coalesce(i.work_ref,'')=$old_ref AND coalesce(i.priority,0)=$old_priority
SET i.note=$note, i.work_ref=$work, i.priority=$priority RETURN i.id"#;
const PUBLISH: &str = r#"MATCH (i:Issue {id:$id})-[:IN_MILESTONE]->(:Milestone)
WHERE i.status='draft' AND i.claim IS NULL AND coalesce(i.note,'')=$old_note AND coalesce(i.work_ref,'')=$old_ref AND coalesce(i.priority,0)=$old_priority
SET i.status='open', i.note=$note, i.work_ref=$work, i.priority=$priority RETURN i.id"#;
const TRANSITION: &str = r#"MATCH (i:Issue {id:$id}) WHERE i.status=$old AND coalesce(i.claim,'')=$claim
AND coalesce(i.note,'')=$old_note AND coalesce(i.work_ref,'')=$old_ref AND coalesce(i.priority,0)=$old_priority
SET i.last_owner=coalesce(i.owner,i.last_owner), i.status=$next, i.note=$note, i.work_ref=$work, i.priority=$priority
REMOVE i.claim, i.owner RETURN i.id"#;
const ADD_DEP: &str = r#"MATCH (i:Issue {id:$id}), (p:Issue {id:$other})
WHERE i.id <> p.id AND i.claim IS NULL AND i.status IN ['draft','open','waiting']
AND NOT EXISTS { MATCH path=shortestPath((p)-[:DEPENDS_ON*]->(i)) }
MERGE (i)-[:DEPENDS_ON]->(p) RETURN i.id"#;
const REMOVE_DEP: &str = r#"MATCH (i:Issue {id:$id})-[r:DEPENDS_ON]->(:Issue {id:$other})
WHERE i.claim IS NULL AND i.status IN ['draft','open','waiting'] DELETE r RETURN i.id"#;
const DRAFT_ISSUE: &str = r#"MATCH (m:Milestone {id:$milestone})
CREATE (i:Issue {id:$id,title:$title,scope:$scope,acceptance:$acceptance,status:'draft',priority:2,source:'Project Desk'})-[:IN_MILESTONE]->(m) RETURN i.id"#;
const EDIT_DEFINITION: &str = r#"MATCH (i:Issue {id:$id})-[r:IN_MILESTONE]->(:Milestone {id:$old_milestone}),(m:Milestone {id:$milestone})
WHERE i.status=$status AND coalesce(i.claim,'')=$claim AND i.title=$old_title AND coalesce(i.scope,'')=$old_scope AND coalesce(i.acceptance,'')=$old_acceptance
DELETE r SET i.title=$title,i.scope=$scope,i.acceptance=$acceptance
MERGE (i)-[:IN_MILESTONE]->(m) RETURN i.id"#;
const EDIT_MILESTONE: &str = r#"MATCH (m:Milestone {id:$id}) WHERE m.title=$old_title AND coalesce(m.exit_test,'')=$old_exit
SET m.title=$title,m.exit_test=$exit RETURN m.id"#;
const NEW_ADR: &str = r#"CREATE (a:ADR {name:$name,title:$title,body:$body,status:'proposed',proposed_on:$day,issue_ids:$issues}) RETURN a.name"#;
const EDIT_ADR: &str = r#"MATCH (a:ADR {name:$name}) WHERE a.status='proposed' AND a.title=$old_title AND a.body=$old_body
AND coalesce(a.issue_ids,[])=$old_issues SET a.title=$title, a.body=$body, a.issue_ids=$issues RETURN a.name"#;
const DECIDE: &str = r#"MATCH (a:ADR {name:$name}) WHERE a.status='proposed' AND a.title=$old_title AND a.body=$old_body AND coalesce(a.issue_ids,[])=$old_issues
SET a.status=$status, a.decided_by=$actor, a.decided_on=$day, a.decision_ref=$ref RETURN a.name"#;
const SUPERSEDE: &str = r#"MATCH (a:ADR {name:$name}),(b:ADR {name:$older}) WHERE a.name<>b.name AND a.status='proposed' AND b.status='accepted'
AND a.title=$old_title AND a.body=$old_body AND coalesce(a.issue_ids,[])=$old_issues
SET a.status='accepted',a.decided_by=$actor,a.decided_on=$day,a.decision_ref=$ref,b.status='superseded'
MERGE (a)-[:SUPERSEDES]->(b) RETURN a.name"#;

#[cfg(test)]
mod tests;
