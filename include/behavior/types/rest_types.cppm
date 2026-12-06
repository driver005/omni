export module behavior:rest_types;

import std;
import interfaces;
import core_serde;
import core_database;
import core_model;
import core_router;
import core_outbox;
import core_cache;
import :services;

export namespace behavior {

/** @brief DB storage fields for a model (db_fields() when present, fields() otherwise). */
template<class T>
using RestStorageFields = decltype(
    []()
    {
        if constexpr (requires { serde::Serializable<T>::db_fields(); }) {
            return serde::Serializable<T>::db_fields();
        } else {
            return serde::Serializable<T>::fields();
        }
    }()
);

/** @brief True when the model declares a soft-delete field. */
template<class T>
inline constexpr bool RestHasSoftDelete = []<std::size_t... I>(std::index_sequence<I...>)
{
    return (... || std::tuple_element_t<I, RestStorageFields<T>>::options.m_soft_delete);
}(std::make_index_sequence<std::tuple_size_v<RestStorageFields<T>>>{});

/** @brief One raw PostgREST filter: `column=operator.value`. */
class RestFilter
{
    public:
    std::string column{};
    std::string op{};
    std::string value{};
};

/** @brief One parsed ORDER BY entry. */
class RestOrder
{
    public:
    std::string column{};
    core::db::SortOrder direction{core::db::SortOrder::ASC};
};

/** @brief Parsed PostgREST query string, still untyped. */
class RestQuery
{
    public:
    std::vector<std::string> select{};
    std::vector<RestOrder> order{};
    std::optional<std::size_t> limit{};
    std::optional<std::size_t> offset{};
    std::string cursor{};
    std::vector<RestFilter> filters{};
    std::vector<std::vector<RestFilter>> or_groups{};
};

/** @brief Field predicates produced by one REST query: AND filters plus OR groups. */
class RestPredicateSet
{
    public:
    std::vector<core::db::Predicate> filters{};
    std::vector<std::vector<core::db::Predicate>> or_groups{};
};

/** @brief PostgREST-compatible error payload: `{code, details, hint, message}`. */
class RestErrorBody
{
    public:
    std::string code{};
    std::string details{};
    std::string hint{};
    std::string message{};
};

/** @brief Per-field encryption configuration. */
class FieldCipherOptions
{
    public:
    std::set<std::string> fields{};
    std::function<std::string(std::string_view)> encrypt{};
    std::function<std::string(std::string_view)> decrypt{};

    [[nodiscard]] bool enabled() const noexcept
    {
        return !fields.empty() && encrypt && decrypt;
    }
};

/** @brief Per-resource installation options. */
class RestOptions
{
    public:
    std::string_view path{};
    bool allow_bulk{true};
    /** @brief Send the created/updated row body even without `Prefer: return=representation`. */
    bool default_representation{false};
    bool create_table{true};
    bool enable_list{true};
    bool enable_create{true};
    bool enable_read{true};
    bool enable_replace{true};
    bool enable_patch{true};
    bool enable_delete{true};
    bool enable_bulk_patch{true};
    bool enable_bulk_delete{true};
    bool cache_reads{false};
    core::cache::Ttl cache_ttl = core::cache::Ttl{}.minutes(1);
    std::function<interfaces::auth::Principal(interfaces::io::IRequest&)> resolve_principal{};
    std::string_view idempotency_header{"idempotency-key"};
    core::cache::Ttl idempotency_ttl = core::cache::Ttl{}.hours(24);
    bool optimistic_concurrency{false};
    std::string_view version_field{};
    std::string_view cursor_field{};
    std::function<std::optional<core::db::Predicate>(
        interfaces::io::IRequest&,
        const interfaces::auth::Principal&
    )> row_scope{};
    core::outbox::OutboxStore* outbox{nullptr};
    class AuditLog* audit{nullptr};
    FieldCipherOptions field_cipher{};
    ResourceServices services{};
    std::function<void(core::router::RouterContext<>&, core::db::Database&)> extend_routes{};
    std::function<core::model::RuleContext(interfaces::io::IRequest&)> resolve_context{};
    std::function<std::vector<core::model::RuleFact>(
        interfaces::io::IRequest&,
        const core::model::RuleContext&
    )> resolve_facts{};
    std::function<std::optional<core::model::RuleFact>(
        std::string_view path,
        std::string_view field
    )> lookup_fact{};
    std::function<std::vector<core::model::RuleFact>(
        const std::vector<std::pair<std::string, std::string>>& keys
    )> lookup_facts{};
    core::model::RuleSolverOptions solver_options{};
    std::shared_ptr<core::model::RuleProofCache> proof_cache{};
};

} // namespace behavior
