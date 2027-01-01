//! The workflows of the CI and the robot of the updates (CIN-1.2, FLU-1.7, TST-2.2, TEC-3.7, TEC-4.4).

mod downloads;
mod robot;
mod runners;
mod safety;
mod tools;
mod yaml;

use crate::finding::Finding;
use crate::repository::Page;

pub(crate) use downloads::check_downloads;
pub(crate) use robot::check_robot;
#[cfg(test)]
use safety::names_secrets;
use yaml::Node;

const FOLDER: &str = ".github/workflows/";

/// A workflow, read once.
struct Workflow<'a> {
    path: &'a str,
    content: Node,
}

pub(crate) fn check_workflows(pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for page in pages.iter().filter(|page| page.path.starts_with(FOLDER)) {
        match yaml::read(&page.content) {
            Ok(content) => {
                let workflow = Workflow {
                    path: &page.path,
                    content,
                };
                findings.extend(safety::check(&workflow));
                findings.extend(runners::check(&workflow));
                findings.extend(tools::check(&workflow));
            }
            Err(reason) => findings.push(Finding::new("CIN-1.2", &page.path, reason)),
        }
    }
    findings
}

impl Workflow<'_> {
    /// Each job with its name.
    fn jobs(&self) -> &[(String, Node)] {
        self.content.get("jobs").map_or(&[], Node::entries)
    }

    fn finding(&self, rule: &'static str, job: &str, reason: impl Into<String>) -> Finding {
        let place = if job.is_empty() {
            self.path.to_owned()
        } else {
            format!("{}, {job}", self.path)
        };
        Finding::new(rule, place, reason)
    }

    /// Whether it runs for a change that somebody sends.
    fn is_of_changes(&self) -> bool {
        self.content
            .get("on")
            .is_some_and(|on| on.has("pull_request"))
    }
}

/// The steps of a job.
fn steps(job: &Node) -> &[Node] {
    job.get("steps").map_or(&[], Node::items)
}

#[cfg(test)]
mod tests;
