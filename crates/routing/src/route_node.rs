use std::collections::HashMap;
use std::sync::Arc;

use crate::resolution::Resolution;
use crate::{Handler, Method};

/// Segment tree used for static and parameterized route matching.
///
/// Static children always win over the parameter child. Backtracking is supported, so a static
/// branch that dead-ends can fall through to a parameter branch without corrupting extracted
/// parameters.
#[derive(Default)]
pub(crate) struct RouteNode {
    static_children: HashMap<String, RouteNode>,
    param_child: Option<Box<RouteNode>>,
    param_name: Option<String>,
    handlers: HashMap<Method, Arc<dyn Handler>>,
}

impl RouteNode {
    /// Creates an empty node.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Inserts a handler for `method` at the path described by `segments`.
    pub(crate) fn insert(&mut self, method: Method, segments: &[&str], handler: Arc<dyn Handler>) {
        let mut node = self;
        for segment in segments {
            if let Some(name) = segment
                .strip_prefix('{')
                .and_then(|value| value.strip_suffix('}'))
            {
                let child = node
                    .param_child
                    .get_or_insert_with(|| Box::new(RouteNode::new()));
                node = &mut *child;
                if node.param_name.is_none() {
                    node.param_name = Some(name.to_owned());
                }
            } else {
                node = node
                    .static_children
                    .entry((*segment).to_owned())
                    .or_default();
            }
        }
        node.handlers.insert(method, handler);
    }

    /// Resolves `segments[index..]` against this node.
    pub(crate) fn resolve(
        &self,
        method: Option<Method>,
        segments: &[&str],
        index: usize,
        params: &mut HashMap<String, String>,
    ) -> Resolution {
        if index == segments.len() {
            if let Some(method) = method
                && let Some(handler) = self.handlers.get(&method)
            {
                return Resolution::Found(Arc::clone(handler));
            }
            if !self.handlers.is_empty() {
                return Resolution::MethodNotAllowed(self.handlers.keys().copied().collect());
            }
            return Resolution::NotFound;
        }

        let segment = segments[index];
        let mut path_exists = false;
        let mut allowed = Vec::new();

        if let Some(child) = self.static_children.get(segment) {
            let mut trial = params.clone();
            match child.resolve(method, segments, index + 1, &mut trial) {
                Resolution::Found(handler) => {
                    *params = trial;
                    return Resolution::Found(handler);
                }
                Resolution::MethodNotAllowed(methods) => {
                    path_exists = true;
                    for candidate in methods {
                        if !allowed.contains(&candidate) {
                            allowed.push(candidate);
                        }
                    }
                }
                Resolution::NotFound => {}
            }
        }

        if let Some(child) = self.param_child.as_deref() {
            let mut trial = params.clone();
            if let Some(name) = child.param_name.as_ref() {
                trial.insert(name.clone(), segment.to_owned());
            }
            match child.resolve(method, segments, index + 1, &mut trial) {
                Resolution::Found(handler) => {
                    *params = trial;
                    return Resolution::Found(handler);
                }
                Resolution::MethodNotAllowed(methods) => {
                    path_exists = true;
                    for candidate in methods {
                        if !allowed.contains(&candidate) {
                            allowed.push(candidate);
                        }
                    }
                }
                Resolution::NotFound => {}
            }
        }

        if path_exists {
            Resolution::MethodNotAllowed(allowed)
        } else {
            Resolution::NotFound
        }
    }
}
