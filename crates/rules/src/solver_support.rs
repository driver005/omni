#[cfg(feature = "solver")]
mod solver_rules {
    use z3::ast::Bool;
    use z3::{Config, SatResult, Solver};

    use crate::{RuleContext, RuleDecision, RuleEvaluator, RuleSet};

    /// Z3-backed evaluator for boolean implication rules.
    ///
    /// Each rule becomes the clause `matched(rule) => decision`, with `matched(rule)` fixed
    /// by context matching. `Allow` and `Deny` are mutually exclusive, so a matching deny
    /// forces denial. The evaluator asks Z3 which decision is *entailed*; when neither is,
    /// the answer is `Unknown`.
    ///
    /// Requires the native z3 library at link time. Off by default and never enabled in tests.
    #[derive(Debug, Clone)]
    pub struct SolverRules {
        rules: RuleSet,
        timeout_ms: Option<u32>,
    }

    impl SolverRules {
        /// Creates a solver evaluator over a rule set.
        #[must_use]
        pub fn new(rules: RuleSet) -> Self {
            Self {
                rules,
                timeout_ms: None,
            }
        }

        /// Bounds each entailment check.
        #[must_use]
        pub fn with_timeout_ms(mut self, timeout_ms: u32) -> Self {
            self.timeout_ms = Some(timeout_ms);
            self
        }

        /// The wrapped rule set.
        #[must_use]
        pub fn rules(&self) -> &RuleSet {
            &self.rules
        }

        fn is_entailed(&self, rules_context: &RuleContext, probe: &str) -> bool {
            let mut config = Config::new();
            if let Some(timeout) = self.timeout_ms {
                config.set_param_value("timeout", &timeout.to_string());
            }

            z3::with_z3_config(&config, move || {
                let solver = Solver::new();
                let allow = Bool::new_const("allow");
                let deny = Bool::new_const("deny");
                solver.assert(deny.implies(allow.not()));

                for (index, rule) in self.rules.rules().iter().enumerate() {
                    let matched = Bool::new_const(format!("rule_{index}"));
                    solver.assert(matched.eq(Bool::from_bool(rule.matches(rules_context))));
                    let target = match rule.decision() {
                        RuleDecision::Deny => &deny,
                        _ => &allow,
                    };
                    solver.assert(matched.implies(target));
                }

                let query = Bool::new_const(probe);
                solver.push();
                solver.assert(query.not());
                let verdict = solver.check();
                let _ = solver.pop(1);
                verdict == SatResult::Unsat
            })
        }
    }

    impl RuleEvaluator for SolverRules {
        fn evaluate(&self, context: &RuleContext) -> RuleDecision {
            if self.rules.rules().iter().all(|rule| !rule.matches(context)) {
                return RuleDecision::Unknown;
            }
            if self.is_entailed(context, "deny") {
                return RuleDecision::Deny;
            }
            if self.is_entailed(context, "allow") {
                return RuleDecision::Allow;
            }
            RuleDecision::Unknown
        }
    }
}

#[cfg(feature = "solver")]
pub use solver_rules::SolverRules;
