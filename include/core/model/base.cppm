export module core_model;

// Generic model surface: CRUD/cache behavior, wire serializer, audit base,
// query base, request policy and outcome helpers.

export import :behavior;
export import :serializer;
export import :audit;
export import :query;
export import :policy_types;
export import :request_support;
export import :outcome;
export import :rule_types;
export import :rule_set;
export import :rule_guard;
export import :rule_expr_types;
export import :rule_expr_builder;
export import :rule_solver;
export import :rule_solver_types;
export import :rule_lookup;
export import :rule_proof_cache;
