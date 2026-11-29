export module app_payment:cards_info_runtime_migrate;
import core_behavior;

import std;
import interfaces;
import core_serde;
import core_error;
import app_context;
import app_model;
import app_store;

import :cards_info_input;
import :cards_info_result;
import :cards_info_runtime_common;

export namespace app::handlers::cards_info {

class MigrateCardsInfoRuntime
{
public:
    explicit MigrateCardsInfoRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    // ───────────────────────── Core: migrate_cards_info ─────────────────────────
    // core/cards_info.rs:127-345,428-450, wrapped by
    // api::server_wrap(Flow::CardsInfoMigrate, ...). No counter in server_wrap;
    // CARDS_INFO_MIGRATED is incremented by the core itself.

    [[nodiscard]] core::behavior::Outcome<std::vector<::app::model::cards_info::CardsInfo>>
    migrate(const core::behavior::CallContext& ctx) const
    {
        const auto input = MigrateCardsInfoData{ctx};
        std::vector<CardsInfo> result{};
        result.reserve(input.records.size());
        std::size_t migrated{0};
        for (const auto& record: input.records) {
            auto flow = card_info_flow(record);
            if (flow) {
                ++migrated;
            }
            result.push_back(migration_response_from(std::move(flow), record));
        }
        m_context.logger()
            .counter("CARDS_INFO_MIGRATED")
            .increment(static_cast<std::uint64_t>(migrated));
        m_context.logger().record_flow("CardsInfoMigrate");
        return std::vector<::app::model::cards_info::CardsInfo>{std::move(result)};
    }

private:
    // ── core/cards_info.rs:179-196 typestate markers ────────────────────────────
    // State/TransitionTo are represented as a local enum + builder; the legal
    // transitions are Fetch->Add/Update and Add/Update->Response.

    enum class MigrateState
    {
        Fetch,
        Add,
        Update,
        Response,
    };

    class CardInfoBuilder
    {
    public:
        CardInfoBuilder() = default;

        [[nodiscard]] CardInfoBuilder set_card_info(CardsInfo record) const
        {
            return CardInfoBuilder{MigrateState::Update, std::move(record)};
        }

        [[nodiscard]] CardInfoBuilder transition() const
        {
            return CardInfoBuilder{MigrateState::Add, std::nullopt};
        }

        [[nodiscard]] CardInfoBuilder set_updated_card_info(CardsInfo record) const
        {
            return CardInfoBuilder{MigrateState::Response, std::move(record)};
        }

        [[nodiscard]] CardInfoBuilder set_added_card_info(CardsInfo record) const
        {
            return CardInfoBuilder{MigrateState::Response, std::move(record)};
        }

        [[nodiscard]] CardsInfo build() const
        {
            return card_info.value_or(CardsInfo{});
        }

        [[nodiscard]] MigrateState state() const noexcept
        {
            return this->state_value;
        }

    private:
        explicit CardInfoBuilder(MigrateState value, std::optional<CardsInfo> record) :
            state_value{value},
            card_info{std::move(record)}
        {
        }

        MigrateState state_value{MigrateState::Fetch};
        std::optional<CardsInfo> card_info{};
    };

    // ── core/cards_info.rs:199-287 CardInfoMigrateExecutor ──────────────────────

    class CardInfoMigrateExecutor
    {
    public:
        CardInfoMigrateExecutor(
            ::app::context::AppContext& context,
            const CardsInfoRuntimeSupport& support,
            const CardsInfo& record
        ) :
            m_context{context},
            m_support{support},
            m_record{record}
        {
        }

        [[nodiscard]] std::expected<std::optional<CardInfoRecord>, AppError> fetch_card_info() const
        {
            // core/cards_info.rs:212-219; storage error maps to InvalidCardIin.
            return m_context.repository().find_card_info_by_string(m_record.card_iin);
        }

        [[nodiscard]] std::expected<CardInfoRecord, AppError> add_card_info() const
        {
            // core/cards_info.rs:221-232; duplicate -> GenericDuplicateError.
            auto added =
                m_context.repository().create_card_info(m_support.to_store_record(m_record));
            if (!added) {
                return std::unexpected{m_support.generic_duplicate_error(
                    "CardInfo with given key already exists in our records"
                )};
            }
            m_support.cache_response(m_record.card_iin, m_support.build_response(m_record));
            return *added;
        }

        [[nodiscard]] std::expected<CardInfoRecord, AppError> update_card_info() const
        {
            // core/cards_info.rs:234-286; last_updated=now(), miss -> GenericNotFoundError.
            auto repository = m_context.repository();
            auto stored = repository.find_card_info_by_string(m_record.card_iin);
            if (!stored) {
                return std::unexpected{m_support.generic_not_found_error(
                    "Blocklist info with given key does not exist in our records"
                )};
            }
            m_support.apply_update(*stored, m_record);
            if (!repository.update_card_info(*stored)) {
                return std::unexpected{
                    m_support.internal_server_error("Failed while updating card info")
                };
            }
            m_support.cache_response(m_record.card_iin, m_support.build_response(m_record));
            return *stored;
        }

    private:
        ::app::context::AppContext& m_context;
        const CardsInfoRuntimeSupport& m_support;
        const CardsInfo& m_record;
    };

    // ── core/cards_info.rs:289-345 CardInfoBuilder::build ───────────────────────

    [[nodiscard]] CardsInfo to_migrate_record(const CardsInfo& response) const
    {
        using namespace ::app::model::cards_info;
        CardsInfo out;
        if (!response.card_iin.empty()) {
            out.card_iin = response.card_iin;
        }
        out.card_issuer = response.card_issuer;
        out.card_network = response.card_network;
        out.card_type = response.card_type;
        out.card_sub_type = response.card_sub_type;
        out.card_issuing_country = response.card_issuing_country;
        out.country_code = response.country_code;
        out.funding_source = response.funding_source;
        out.card_iin_type = response.card_iin_type;
        out.virtual_card = response.virtual_card;
        out.gambling_blocked = response.gambling_blocked;
        out.co_badged_card_networks = response.co_badged_card_networks;
        out.card_segment_type = response.card_segment_type;
        out.numeric_country_code = response.numeric_country_code;
        out.prepaid = response.prepaid;
        out.regulated = response.regulated;
        out.issuer_phone = response.issuer_phone;
        out.issuer_url = response.issuer_url;
        out.regulated_name = response.regulated_name;
        out.reloadable_prepaid = response.reloadable_prepaid;
        out.account_updater = response.account_updater;
        out.account_level_management = response.account_level_management;
        out.domestic_only = response.domestic_only;
        out.level_two_supported = response.level_two_supported;
        out.level_three_supported = response.level_three_supported;
        out.issuer_currency = response.issuer_currency;
        out.combo_card = response.combo_card;
        out.authentication = response.authentication;
        out.cost = response.cost;
        out.issuer_supports_tokenization = response.issuer_supports_tokenization;
        out.billpay_enabled = response.billpay_enabled;
        out.ecom_enabled = response.ecom_enabled;
        out.flexible_credential_supported = response.flexible_credential_supported;
        out.card_subtype_code = response.card_subtype_code;
        out.multi_account_access_indicator = response.multi_account_access_indicator;
        return out;
    }

    [[nodiscard]] CardsInfo migrate_record_from_store(const CardInfoRecord& record) const
    {
        auto fallback = m_support.cached_response(record.get_iin()).value_or(CardsInfo{});
        return to_migrate_record(
            m_support.response_from_store_enriched(record, std::move(fallback))
        );
    }

    // ── core/cards_info.rs:428-450 card_info_flow ───────────────────────────────

    [[nodiscard]] std::expected<CardsInfo, std::string>
    card_info_flow(const CardsInfo& record) const
    {
        const auto builder = CardInfoBuilder{};
        const CardInfoMigrateExecutor executor{m_context, m_support, record};
        auto fetched = executor.fetch_card_info();
        if (!fetched) {
            return std::unexpected{fetched.error().message};
        }
        if (*fetched) {
            // Fetch -> Update -> Response.
            const auto updated_builder =
                builder.set_card_info(migrate_record_from_store(**fetched));
            auto updated = executor.update_card_info();
            if (!updated) {
                return std::unexpected{updated.error().message};
            }
            return updated_builder.set_updated_card_info(migrate_record_from_store(*updated))
                .build();
        }
        // Fetch -> Add -> Response.
        const auto added_builder = builder.transition();
        auto added = executor.add_card_info();
        if (!added) {
            return std::unexpected{added.error().message};
        }
        return added_builder.set_added_card_info(migrate_record_from_store(*added)).build();
    }

    // ── api_models/cards_info.rs:349-406 CardsInfo::from ────────

    [[nodiscard]] CardsInfo migration_response_from(
        std::expected<CardsInfo, std::string> outcome,
        const CardsInfo& record
    ) const
    {
        using namespace ::app::model::cards_info;
        CardsInfo out;
        out.card_iin = record.card_iin;
        out.line_number = record.line_number;
        if (outcome) {
            const auto& res = *outcome;
            out.card_issuer = res.card_issuer;
            out.card_network = res.card_network;
            out.card_type = res.card_type;
            out.card_sub_type = res.card_sub_type;
            out.card_issuing_country = res.card_issuing_country;
            out.country_code = res.country_code;
            out.funding_source = res.funding_source;
            out.card_iin_type = res.card_iin_type;
            out.virtual_card = res.virtual_card;
            out.gambling_blocked = res.gambling_blocked;
            out.co_badged_card_networks = res.co_badged_card_networks;
            out.card_segment_type = res.card_segment_type;
            out.numeric_country_code = res.numeric_country_code;
            out.prepaid = res.prepaid;
            out.regulated = res.regulated;
            out.issuer_phone = res.issuer_phone;
            out.issuer_url = res.issuer_url;
            out.regulated_name = res.regulated_name;
            out.reloadable_prepaid = res.reloadable_prepaid;
            out.account_updater = res.account_updater;
            out.account_level_management = res.account_level_management;
            out.domestic_only = res.domestic_only;
            out.level_two_supported = res.level_two_supported;
            out.level_three_supported = res.level_three_supported;
            out.issuer_currency = res.issuer_currency;
            out.combo_card = res.combo_card;
            out.authentication = res.authentication;
            out.cost = res.cost;
            out.issuer_supports_tokenization = res.issuer_supports_tokenization;
            out.billpay_enabled = res.billpay_enabled;
            out.ecom_enabled = res.ecom_enabled;
            out.flexible_credential_supported = res.flexible_credential_supported;
            out.card_subtype_code = res.card_subtype_code;
            out.multi_account_access_indicator = res.multi_account_access_indicator;
            out.migration_status = CardInfoMigrationStatus::Success;
        } else {
            // Err(e) -> default fields, migration_error = e, status Failed.
            out.migration_status = CardInfoMigrationStatus::Failed;
            out.migration_error = std::string{outcome.error(});
        }
        return out;
    }

    ::app::context::AppContext& m_context;
    CardsInfoRuntimeSupport m_support;
};

} // namespace app::handlers::cards_info
