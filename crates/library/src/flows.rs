//! A paper rehearsal keeps its own ordered study links as the portfolio edition changes.
use super::{Library, Uuid, one};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::collections::HashSet;

impl Library {
    pub async fn save_paper_flow(&self, cards: Vec<Uuid>) -> Result<()> {
        ensure!(
            (3..=4).contains(&cards.len()),
            "Choose three screens and an optional error card"
        );
        ensure!(
            cards.iter().collect::<HashSet<_>>().len() == cards.len(),
            "Choose a different drawing for each screen"
        );
        self.dispatch(move |repo| {
            let key = json!(cards[0]);
            repo.engine()?.transaction(|engine| {
                one(engine.query("MERGE (f:PaperFlow {id:$id}) RETURN f.id", &[("id", key.clone())])?)?;
                engine.query("MATCH (:PaperFlow {id:$id})-[r:SHOWS]->(:Attempt) DELETE r", &[("id", key.clone())])?;
                for (index, id) in cards.iter().enumerate() {
                    let result = engine.query(
                        "MATCH (f:PaperFlow {id:$flow}), (a:Attempt {id:$study}) CREATE (f)-[:SHOWS {position:$index}]->(a) RETURN a.id",
                        &[("flow", key.clone()), ("study", json!(id)), ("index", json!(index))],
                    )?;
                    ensure!(result.len() == 1, "A selected screen drawing could not be found");
                }
                Ok(())
            })
        }).await
    }

    pub async fn paper_flows(&self) -> Result<Vec<Vec<Uuid>>> {
        self.dispatch(|repo| {
            let engine = repo.engine()?;
            let flows = engine.query("MATCH (f:PaperFlow) RETURN f.id ORDER BY f.id", &[])?;
            flows.into_iter().map(|id| {
                let rows = engine.query("MATCH (:PaperFlow {id:$id})-[r:SHOWS]->(a:Attempt) RETURN a.id ORDER BY r.position", &[("id",json!(id))])?;
                rows.into_iter().map(|s| Uuid::parse_str(&s).context("Read saved screen study ID")).collect()
            }).collect()
        }).await
    }
}
