export module core_model:rule_solver_types;

import std;

export namespace core::model {

enum class LikeDialect
{
    postgres,
    mysql,
    sql_server,
};

enum class RuleResult
{
    proved,
    disproved,
    unknown,
};

class RuleSolverOptions
{
    public:
    std::uint32_t timeout_ms{1'000};
    std::uint32_t nonlinear_timeout_ms{5'000};
    std::size_t max_nodes{1'024};
    std::size_t max_facts{20};
    bool allow_nonlinear{true};
    char like_escape{'\\'};
    LikeDialect like_dialect{LikeDialect::postgres};
};

class RuleDecision
{
    public:
    RuleResult result{RuleResult::unknown};
    std::string reason{};
};

} // namespace core::model
