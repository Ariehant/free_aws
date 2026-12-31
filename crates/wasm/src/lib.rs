//! Browser bindings. JSON strings cross the boundary; failures come back as
//! `{"error": {...}}` so the interface never has to parse an exception.

use pathway_core::engine::{self, Plan, Request};
use pathway_core::ics::{Schedule, calendar};
use pathway_core::model::{Catalog, Resource};
use pathway_core::{graph, layout};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Engine {
    catalog: Catalog,
}

fn failure(code: &str, message: impl ToString) -> String {
    json!({"error": {"code": code, "message": message.to_string()}}).to_string()
}

fn success(value: impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(v) => json!({ "ok": v }).to_string(),
        Err(e) => failure("internal", e),
    }
}

macro_rules! parse {
    ($text:expr) => {
        match serde_json::from_str($text) {
            Ok(v) => v,
            Err(e) => return failure("bad-input", e),
        }
    };
}

#[wasm_bindgen]
impl Engine {
    /// `graph` is the catalog without resources.
    #[wasm_bindgen(constructor)]
    pub fn new(graph: &str) -> Result<Engine, JsError> {
        Ok(Engine {
            catalog: serde_json::from_str(graph)?,
        })
    }

    /// Resource shards to load before calling [`Engine::plan`].
    pub fn shards(&self, request: &str) -> String {
        let req: Request = parse!(request);
        match engine::relevant_skills(&self.catalog, &req) {
            Ok(relevant) => success(self.catalog.shards_for(&relevant)),
            Err(e) => failure(e.code(), e),
        }
    }

    /// Skills a request would need, in learning order. Used to ask only about
    /// relevant prior knowledge.
    pub fn needed(&self, request: &str) -> String {
        let req: Request = parse!(request);
        match engine::needed_skills(&self.catalog, &req) {
            Ok(needed) => match graph::order(&self.catalog, &needed) {
                Ok(order) => success(order),
                Err(stuck) => failure("cycle", stuck.join(", ")),
            },
            Err(e) => failure(e.code(), e),
        }
    }

    pub fn add_shard(&mut self, resources: &str) -> String {
        let list: Vec<Resource> = parse!(resources);
        let n = list.len();
        // Cross-domain records appear in several shards; the map keeps one.
        self.catalog.add_resources(list);
        self.catalog.duplicates.clear();
        success(n)
    }

    pub fn plan(&self, request: &str) -> String {
        let req: Request = parse!(request);
        match engine::plan(&self.catalog, &req) {
            Ok(plan) => success(plan),
            Err(e) => failure(e.code(), e),
        }
    }

    pub fn calendar(&self, plan: &str, schedule: &str) -> String {
        let plan: Plan = parse!(plan);
        let schedule: Schedule = parse!(schedule);
        match calendar(&self.catalog, &plan, &schedule) {
            Ok(text) => success(Value::String(text)),
            Err(e) => failure("schedule", e),
        }
    }

    /// Prerequisite graph of a list of skill ids. Text is escaped.
    pub fn graph(&self, skills: &str, base: &str) -> String {
        let skills: BTreeSet<String> = parse!(skills);
        let known: BTreeSet<String> = skills
            .into_iter()
            .filter(|s| self.catalog.skills.contains_key(s))
            .collect();
        success(Value::String(layout::svg(
            &self.catalog,
            &known,
            None,
            base,
            "Skills in your path and what each one builds on",
        )))
    }
}
