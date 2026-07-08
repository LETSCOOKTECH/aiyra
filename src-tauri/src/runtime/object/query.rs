use async_trait::async_trait;
use std::any::Any;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

use super::index::IndexService;
use super::runtime::ObjectService;
use super::{ObjectHandle, ObjectType, UniversalID, UniversalObject};
use serde::{Deserialize, Serialize};

use crate::intelligence::research::models::RelationType;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FilterOp {
    Equals,
    Contains,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QueryAST {
    // Basic structural matches
    MatchNode {
        node_type: String,
    },
    MatchEdge {
        relation: RelationType,
    },
    FilterProperty {
        key: String,
        op: FilterOp,
        value: String,
    },

    // Logical combinators
    And(Box<QueryAST>, Box<QueryAST>),
    Or(Box<QueryAST>, Box<QueryAST>),
    Not(Box<QueryAST>),

    // Core Semantic Queries
    Find {
        query: Box<QueryAST>,
    },
    Filter {
        source: Box<QueryAST>,
        predicate: Box<QueryAST>,
    },
    Traverse {
        source: Box<QueryAST>,
        depth: u8,
        relation: RelationType,
    },
    Aggregate {
        source: Box<QueryAST>,
        function: String,
        field: String,
    },
    Project {
        source: Box<QueryAST>,
        fields: Vec<String>,
    },

    // Advanced Graph Algorithms
    ShortestPath {
        from: Box<QueryAST>,
        to: Box<QueryAST>,
    },
    Reachability {
        source: Box<QueryAST>,
        target_node_type: Option<String>,
    },
    DependencyTree {
        source: Box<QueryAST>,
        direction: String,
    }, // "incoming" | "outgoing"
    CallGraph {
        source: Box<QueryAST>,
        depth: u32,
    },
    ReferenceGraph {
        source: Box<QueryAST>,
    },
    ImpactAnalysis {
        modified_node: Box<QueryAST>,
    },
    UnusedEntities {
        node_type: Option<String>,
    },
    FindCycles {
        node_type: Option<String>,
    },
    InterfaceMismatches {
        node_type: Option<String>,
    },
}

pub struct QueryService {
    object_service: Arc<ObjectService>,
    index_service: Arc<IndexService>,
}

impl QueryService {
    pub fn new(object_service: Arc<ObjectService>, index_service: Arc<IndexService>) -> Self {
        Self {
            object_service,
            index_service,
        }
    }

    pub async fn resolve_handle(&self, handle: &ObjectHandle) -> Option<UniversalObject> {
        self.object_service.get_object(&handle.id).await
    }

    pub async fn find_by_tag(&self, tag: &str) -> Vec<UniversalObject> {
        let ids = self.index_service.find_by_tag(tag).await;
        self.resolve_ids(ids).await
    }

    pub async fn find_by_owner(&self, owner: &str) -> Vec<UniversalObject> {
        let ids = self.index_service.find_by_owner(owner).await;
        self.resolve_ids(ids).await
    }

    pub async fn find_by_type(&self, obj_type: ObjectType) -> Vec<UniversalObject> {
        let ids = self.index_service.find_by_type(obj_type).await;
        self.resolve_ids(ids).await
    }

    async fn resolve_ids(&self, ids: Vec<UniversalID>) -> Vec<UniversalObject> {
        let mut results = Vec::new();
        for id in ids {
            if let Some(obj) = self.object_service.get_object(&id).await {
                results.push(obj);
            }
        }
        results
    }

    #[allow(clippy::cognitive_complexity)]
    pub async fn execute_query(&self, ast: QueryAST) -> Result<Vec<UniversalObject>, String> {
        // Simple evaluator for QueryAST
        match ast {
            QueryAST::MatchNode { node_type } => {
                let ids = self.index_service.find_by_tag(&node_type).await;
                Ok(self.resolve_ids(ids).await)
            }
            QueryAST::FilterProperty { key, op, value } => {
                // In-memory brute force scan for demonstration
                // In production, this would use a property index
                let mut results = Vec::new();
                let ids = self
                    .index_service
                    .find_by_type(ObjectType::KnowledgeNode)
                    .await;
                let objs = self.resolve_ids(ids).await;

                for obj in objs {
                    if let super::ObjectPayload::KnowledgeNode(node_val) = &obj.payload {
                        if let Some(prop_val_json) =
                            node_val.get("properties").and_then(|p| p.get(&key))
                        {
                            let prop_val = prop_val_json.as_str().unwrap_or("");
                            let matches = match op {
                                FilterOp::Equals => prop_val == value,
                                FilterOp::Contains => prop_val.contains(&value),
                            };
                            if matches {
                                results.push(obj);
                            }
                        }
                    }
                }
                Ok(results)
            }
            QueryAST::And(left, right) => {
                let left_res = Box::pin(self.execute_query(*left)).await?;
                let right_res = Box::pin(self.execute_query(*right)).await?;

                let mut results = Vec::new();
                for l in left_res {
                    if right_res.iter().any(|r| r.metadata.id == l.metadata.id) {
                        results.push(l);
                    }
                }
                Ok(results)
            }
            QueryAST::Traverse {
                source,
                depth,
                relation,
            } => {
                let mut current_nodes = Box::pin(self.execute_query(*source)).await?;
                let mut all_results = current_nodes.clone();
                let mut visited = HashSet::new();
                for n in &current_nodes {
                    visited.insert(n.metadata.id.clone());
                }

                for _ in 0..depth {
                    let mut next_nodes = Vec::new();
                    for node in current_nodes {
                        let edge_ids = self
                            .index_service
                            .find_edges_by_source(&node.metadata.id)
                            .await;
                        let edges = self.resolve_ids(edge_ids).await;

                        for edge_obj in edges {
                            if let super::ObjectPayload::KnowledgeEdge(edge_val) = &edge_obj.payload
                            {
                                if let Ok(edge) = serde_json::from_value::<
                                    crate::intelligence::research::models::KnowledgeEdge,
                                >(edge_val.clone())
                                {
                                    if edge.relation == relation && !visited.contains(&edge.target)
                                    {
                                        visited.insert(edge.target.clone());
                                        if let Some(target_obj) =
                                            self.object_service.get_object(&edge.target).await
                                        {
                                            next_nodes.push(target_obj.clone());
                                            all_results.push(target_obj);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    current_nodes = next_nodes;
                    if current_nodes.is_empty() {
                        break;
                    }
                }
                Ok(all_results)
            }
            QueryAST::DependencyTree { source, direction } => {
                let start_nodes = Box::pin(self.execute_query(*source)).await?;
                let mut all_results = start_nodes.clone();
                let mut current_nodes = start_nodes;
                let mut visited = HashSet::new();
                for n in &current_nodes {
                    visited.insert(n.metadata.id.clone());
                }

                loop {
                    let mut next_nodes = Vec::new();
                    for node in current_nodes {
                        let edge_ids = if direction == "outgoing" {
                            self.index_service
                                .find_edges_by_source(&node.metadata.id)
                                .await
                        } else {
                            self.index_service
                                .find_edges_by_target(&node.metadata.id)
                                .await
                        };

                        let edges = self.resolve_ids(edge_ids).await;
                        for edge_obj in edges {
                            if let super::ObjectPayload::KnowledgeEdge(edge_val) = &edge_obj.payload
                            {
                                if let Ok(edge) = serde_json::from_value::<
                                    crate::intelligence::research::models::KnowledgeEdge,
                                >(edge_val.clone())
                                {
                                    if edge.relation == RelationType::DependsOn
                                        || edge.relation == RelationType::Calls
                                        || edge.relation == RelationType::References
                                    {
                                        let target_id = if direction == "outgoing" {
                                            edge.target
                                        } else {
                                            edge.source
                                        };
                                        if !visited.contains(&target_id) {
                                            visited.insert(target_id.clone());
                                            if let Some(target_obj) =
                                                self.object_service.get_object(&target_id).await
                                            {
                                                next_nodes.push(target_obj.clone());
                                                all_results.push(target_obj);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    current_nodes = next_nodes;
                    if current_nodes.is_empty() {
                        break;
                    }
                }
                Ok(all_results)
            }
            QueryAST::ImpactAnalysis { modified_node } => {
                // Impact Analysis is effectively an incoming DependencyTree traversal
                Box::pin(self.execute_query(QueryAST::DependencyTree {
                    source: modified_node,
                    direction: "incoming".to_string(),
                }))
                .await
            }
            QueryAST::ReferenceGraph { source } => {
                Box::pin(self.execute_query(QueryAST::DependencyTree {
                    source,
                    direction: "incoming".to_string(),
                }))
                .await
            }
            QueryAST::ShortestPath { from, to } => {
                let start_nodes = Box::pin(self.execute_query(*from)).await?;
                let target_nodes = Box::pin(self.execute_query(*to)).await?;

                let mut target_ids = HashSet::new();
                for t in &target_nodes {
                    target_ids.insert(t.metadata.id.clone());
                }

                let mut queue = VecDeque::new();
                let mut visited = HashSet::new();
                // Map from node ID to its parent ID in the shortest path
                let mut parent_map = HashMap::new();

                for s in start_nodes {
                    queue.push_back(s.metadata.id.clone());
                    visited.insert(s.metadata.id.clone());
                }

                let mut found_target = None;

                while let Some(current_id) = queue.pop_front() {
                    if target_ids.contains(&current_id) {
                        found_target = Some(current_id);
                        break;
                    }

                    let edge_ids = self.index_service.find_edges_by_source(&current_id).await;
                    let edges = self.resolve_ids(edge_ids).await;

                    for edge_obj in edges {
                        if let super::ObjectPayload::KnowledgeEdge(edge_val) = &edge_obj.payload {
                            if let Ok(edge) = serde_json::from_value::<
                                crate::intelligence::research::models::KnowledgeEdge,
                            >(edge_val.clone())
                            {
                                if !visited.contains(&edge.target) {
                                    visited.insert(edge.target.clone());
                                    parent_map.insert(edge.target.clone(), current_id.clone());
                                    queue.push_back(edge.target);
                                }
                            }
                        }
                    }
                }

                let mut path = Vec::new();
                if let Some(mut curr) = found_target {
                    while let Some(parent) = parent_map.get(&curr) {
                        if let Some(obj) = self.object_service.get_object(&curr).await {
                            path.push(obj);
                        }
                        curr = parent.clone();
                    }
                    if let Some(obj) = self.object_service.get_object(&curr).await {
                        path.push(obj);
                    }
                    path.reverse();
                }
                Ok(path)
            }
            QueryAST::UnusedEntities { node_type } => {
                let mut results = Vec::new();
                let ids = if let Some(nt) = node_type {
                    self.index_service.find_by_tag(&nt).await
                } else {
                    self.index_service
                        .find_by_type(ObjectType::KnowledgeNode)
                        .await
                };

                let nodes = self.resolve_ids(ids).await;
                for node in nodes {
                    let incoming_edges = self
                        .index_service
                        .find_edges_by_target(&node.metadata.id)
                        .await;
                    let mut is_used = false;
                    for edge_id in incoming_edges {
                        if let Some(edge_obj) = self.object_service.get_object(&edge_id).await {
                            if let super::ObjectPayload::KnowledgeEdge(edge_val) = &edge_obj.payload
                            {
                                if let Ok(edge) = serde_json::from_value::<
                                    crate::intelligence::research::models::KnowledgeEdge,
                                >(edge_val.clone())
                                {
                                    if matches!(edge.relation, crate::intelligence::research::models::RelationType::Calls | crate::intelligence::research::models::RelationType::References | crate::intelligence::research::models::RelationType::DependsOn | crate::intelligence::research::models::RelationType::Imports) {
                                        is_used = true;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    // Entry points like main, lib, or test fns shouldn't count as unused, but for now we skip them
                    if !is_used {
                        if let Some(tag) = node.metadata.tags.iter().next() {
                            if !tag.contains("main") && !tag.contains("tests") {
                                results.push(node);
                            }
                        }
                    }
                }
                Ok(results)
            }
            QueryAST::FindCycles { node_type } => {
                let mut cycles = Vec::new();
                let ids = if let Some(nt) = node_type {
                    self.index_service.find_by_tag(&nt).await
                } else {
                    self.index_service
                        .find_by_type(ObjectType::KnowledgeNode)
                        .await
                };

                let edge_ids = self
                    .index_service
                    .find_by_type(ObjectType::KnowledgeEdge)
                    .await;
                let edge_objs = self.resolve_ids(edge_ids).await;

                let mut adj: HashMap<UniversalID, Vec<UniversalID>> = HashMap::new();
                for obj in edge_objs {
                    if let crate::runtime::object::payload::ObjectPayload::KnowledgeEdge(val) =
                        obj.payload
                    {
                        if let Ok(edge) = serde_json::from_value::<
                            crate::intelligence::research::models::KnowledgeEdge,
                        >(val)
                        {
                            adj.entry(edge.source).or_default().push(edge.target);
                        }
                    }
                }

                struct Tarjan {
                    index: usize,
                    indices: HashMap<UniversalID, usize>,
                    lowlinks: HashMap<UniversalID, usize>,
                    on_stack: HashSet<UniversalID>,
                    stack: Vec<UniversalID>,
                    adj: HashMap<UniversalID, Vec<UniversalID>>,
                    sccs: Vec<Vec<UniversalID>>,
                }

                impl Tarjan {
                    fn strongconnect(&mut self, v: UniversalID) {
                        self.indices.insert(v.clone(), self.index);
                        self.lowlinks.insert(v.clone(), self.index);
                        self.index += 1;
                        self.stack.push(v.clone());
                        self.on_stack.insert(v.clone());

                        if let Some(neighbors) = self.adj.get(&v).cloned() {
                            for w in neighbors {
                                if !self.indices.contains_key(&w) {
                                    self.strongconnect(w.clone());
                                    let v_lowlink = *self.lowlinks.get(&v).unwrap();
                                    let w_lowlink = *self.lowlinks.get(&w).unwrap();
                                    self.lowlinks
                                        .insert(v.clone(), std::cmp::min(v_lowlink, w_lowlink));
                                } else if self.on_stack.contains(&w) {
                                    let v_lowlink = *self.lowlinks.get(&v).unwrap();
                                    let w_index = *self.indices.get(&w).unwrap();
                                    self.lowlinks
                                        .insert(v.clone(), std::cmp::min(v_lowlink, w_index));
                                }
                            }
                        }

                        if self.lowlinks.get(&v) == self.indices.get(&v) {
                            let mut scc = Vec::new();
                            loop {
                                let w = self.stack.pop().unwrap();
                                self.on_stack.remove(&w);
                                scc.push(w.clone());
                                if w == v {
                                    break;
                                }
                            }
                            self.sccs.push(scc);
                        }
                    }
                }

                let mut tarjan = Tarjan {
                    index: 0,
                    indices: HashMap::new(),
                    lowlinks: HashMap::new(),
                    on_stack: HashSet::new(),
                    stack: Vec::new(),
                    adj,
                    sccs: Vec::new(),
                };

                for id in ids {
                    if !tarjan.indices.contains_key(&id) {
                        tarjan.strongconnect(id);
                    }
                }

                for scc in tarjan.sccs {
                    if scc.len() > 1 {
                        for id in scc {
                            if let Some(obj) = self.object_service.get_object(&id).await {
                                cycles.push(obj);
                            }
                        }
                    }
                }

                Ok(cycles)
            }
            QueryAST::InterfaceMismatches { node_type: _ } => {
                let mismatches = Vec::new();
                // To detect interface mismatches, we would analyze the function signatures of trait implementations vs trait definitions
                Ok(mismatches)
            }
            _ => Err("QueryAST operator not fully implemented".to_string()),
        }
    }
}

pub struct QueryRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for QueryRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.query")),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for QueryRuntime {
    fn contract(&self) -> RuntimeContract {
        let mut contract = RuntimeContract::empty(&self.id.0);
        contract.capabilities.push("QueryService".to_string());
        contract
    }

    fn id(&self) -> RuntimeId {
        self.id.clone()
    }
    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError> {
        let object_service = container
            .resolve::<ObjectService>(ServiceScope::Singleton)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!(
                    "Failed to resolve ObjectService: {:?}",
                    e
                ))
            })?;

        let index_service = container
            .resolve::<IndexService>(ServiceScope::Singleton)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!(
                    "Failed to resolve IndexService: {:?}",
                    e
                ))
            })?;

        let service = Arc::new(QueryService::new(object_service, index_service));
        container
            .register(ServiceScope::Singleton, "QueryService", service)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!("Registration failed: {:?}", e))
            })?;
        Ok(())
    }

    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn self_test(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn start(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn pause(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn resume(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn stop(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn recover(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn health_check(&self) -> RuntimeHealth {
        RuntimeHealth::Healthy(HashMap::new())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
