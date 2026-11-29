module;
export module app_model:cards_info;

import core_serde;
import core_behavior;

import std;
import app_connector;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::model::cards_info {

// ─── helper enums / row types retained from the original ───
class CardAuthenticationValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class CardCostValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class CardInfoMigrationStatus
{
    Success,
    Failed,
};

class CardNetworkValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class FundingSourceValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class PanOrTokenValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

// ─── shared serde value used for merged field conflicts ───
struct SecretSerdeValueValue
{
    std::string value{};

    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }
};

// ─── unified model ───
class CardsInfo : public core::behavior::Query<CardsInfo>
{
public:
    std::optional<bool> account_level_management{};
    std::optional<bool> account_updater{};
    std::optional<CardAuthenticationValue> authentication{};
    std::optional<std::string> bank_code{};
    std::optional<std::string> bank_code_id{};
    std::optional<bool> billpay_enabled{};
    std::optional<std::string> card_iin{};
    SecretSerdeValueValue card_iin_type{};
    std::optional<std::string> card_issuer{};
    std::optional<std::string> card_issuing_country{};
    SecretSerdeValueValue card_network{};
    std::optional<std::string> card_segment_type{};
    std::optional<std::string> card_sub_type{};
    std::optional<std::string> card_subtype{};
    std::optional<std::string> card_subtype_code{};
    std::optional<std::string> card_type{};
    std::optional<std::string> client_secret{};
    std::optional<CoBadgedCardNetworkMetadataValue> co_badged_card_networks{};
    std::optional<std::string> combo_card{};
    std::optional<CardCostValue> cost{};
    std::optional<std::string> country_code{};
    std::optional<bool> domestic_only{};
    std::optional<bool> ecom_enabled{};
    std::optional<bool> flexible_credential_supported{};
    SecretSerdeValueValue funding_source{};
    std::optional<bool> gambling_blocked{};
    std::optional<std::string> issuer_currency{};
    std::optional<std::string> issuer_phone{};
    std::optional<bool> issuer_supports_tokenization{};
    std::optional<std::string> issuer_url{};
    std::optional<std::string> last_updated_provider{};
    std::optional<bool> level_three_supported{};
    std::optional<bool> level_two_supported{};
    std::optional<std::int64_t> line_number{};
    std::optional<std::string> migration_error{};
    CardInfoMigrationStatus migration_status{};
    std::optional<std::string> multi_account_access_indicator{};
    std::optional<std::string> numeric_country_code{};
    std::optional<bool> prepaid{};
    std::optional<bool> regulated{};
    std::optional<std::string> regulated_name{};
    std::optional<bool> reloadable_prepaid{};
    std::string value{};
    std::optional<bool> virtual_card{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<CardsInfo>::audit_metadata(),
            core::behavior::Query<CardsInfo>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "account_level_management",
                    &CardsInfo::account_level_management,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "account_updater",
                    &CardsInfo::account_updater,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication",
                    &CardsInfo::authentication,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"bank_code", &CardsInfo::bank_code, serde::FieldOptions{}>{},
                serde::FieldMeta<"bank_code_id", &CardsInfo::bank_code_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billpay_enabled",
                    &CardsInfo::billpay_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"card_iin", &CardsInfo::card_iin, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"card_iin_type", &CardsInfo::card_iin_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_issuer", &CardsInfo::card_issuer, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_issuing_country",
                    &CardsInfo::card_issuing_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"card_network", &CardsInfo::card_network, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_segment_type",
                    &CardsInfo::card_segment_type,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"card_sub_type", &CardsInfo::card_sub_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_subtype", &CardsInfo::card_subtype, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_subtype_code",
                    &CardsInfo::card_subtype_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"card_type", &CardsInfo::card_type, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"client_secret", &CardsInfo::client_secret, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "co_badged_card_networks",
                    &CardsInfo::co_badged_card_networks,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"combo_card", &CardsInfo::combo_card, serde::FieldOptions{}>{},
                serde::FieldMeta<"cost", &CardsInfo::cost, serde::FieldOptions{}>{},
                serde::FieldMeta<"country_code", &CardsInfo::country_code, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"domestic_only", &CardsInfo::domestic_only, serde::FieldOptions{}>{},
                serde::FieldMeta<"ecom_enabled", &CardsInfo::ecom_enabled, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "flexible_credential_supported",
                    &CardsInfo::flexible_credential_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "funding_source",
                    &CardsInfo::funding_source,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gambling_blocked",
                    &CardsInfo::gambling_blocked,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "issuer_currency",
                    &CardsInfo::issuer_currency,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"issuer_phone", &CardsInfo::issuer_phone, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "issuer_supports_tokenization",
                    &CardsInfo::issuer_supports_tokenization,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"issuer_url", &CardsInfo::issuer_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "last_updated_provider",
                    &CardsInfo::last_updated_provider,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "level_three_supported",
                    &CardsInfo::level_three_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "level_two_supported",
                    &CardsInfo::level_two_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"line_number", &CardsInfo::line_number, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "migration_error",
                    &CardsInfo::migration_error,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "migration_status",
                    &CardsInfo::migration_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "multi_account_access_indicator",
                    &CardsInfo::multi_account_access_indicator,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "numeric_country_code",
                    &CardsInfo::numeric_country_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"prepaid", &CardsInfo::prepaid, serde::FieldOptions{}>{},
                serde::FieldMeta<"regulated", &CardsInfo::regulated, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "regulated_name",
                    &CardsInfo::regulated_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "reloadable_prepaid",
                    &CardsInfo::reloadable_prepaid,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &CardsInfo::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"virtual_card", &CardsInfo::virtual_card, serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "cards_info_request_params";
    }
};

} // namespace app::model::cards_info
