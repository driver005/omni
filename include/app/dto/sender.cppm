module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:sender;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::sender {

class AddressDetailsValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class EmailValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MaskedEmailValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MaskedPhoneNumberValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class PhoneDetailsValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class SecretDateValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class SecretStringValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class SenderDetails
{
    Individual,
    Corporate,
};

enum class SenderDetailsResponse
{
    Individual,
    Corporate,
};

enum class SourceOfFunds
{
    Credit,
    Debit,
    Prepaid,
    DepositAccount,
    MobileMoneyAccount,
    Cash,
};

class MaskedSenderPhoneDetails
{
public:
    void set_number(std::optional<MaskedPhoneNumberValue> value)
    {
        number = std::move(value);
    }

    [[nodiscard]] const std::optional<MaskedPhoneNumberValue>& get_number() const noexcept
    {
        return number;
    }

    void set_country_code(std::optional<std::string> value)
    {
        country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_country_code() const noexcept
    {
        return country_code;
    }

    std::optional<MaskedPhoneNumberValue> number{};
    std::optional<std::string> country_code{};
};

class SecretSerdeValueValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

// ─── unified model ───
class Sender : public core::behavior::Query<Sender>
{
public:
    std::string value{};
    SecretStringValue company_name{};
    std::optional<AddressDetailsValue> address{};
    std::optional<SecretSerdeValueValue> email{};
    std::optional<SecretSerdeValueValue> phone{};
    std::optional<SecretStringValue> reference_id{};
    std::optional<SourceOfFunds> source_of_funds{};
    std::optional<SecretStringValue> first_name{};
    std::optional<SecretStringValue> last_name{};
    std::optional<SecretDateValue> date_of_birth{};
    std::optional<MaskedPhoneNumberValue> number{};
    std::optional<std::string> country_code{};

    std::vector<serde::Value> data{};
    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
    uuids::uuid merchant_id{};
    uuids::uuid profile_id{};
    uuids::uuid customer_id{};
    uuids::uuid merchant_reference_id{};
    std::optional<std::string> merchant_name{};
    std::optional<std::string> connector{};
    uuids::uuid merchant_connector_id{};
    uuids::uuid attempt_id{};
    uuids::uuid connector_transaction_id{};
    uuids::uuid connector_refund_id{};
    std::int64_t amount{};
    std::int64_t net_amount{};
    std::optional<std::string> currency{};
    std::optional<std::string> surcharge_refund_amount{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<std::string> unified_code{};
    std::optional<std::string> unified_message{};
    std::optional<std::string> name{};
    std::optional<std::string> phone_country_code{};
    std::optional<std::string> billing{};
    std::optional<std::string> shipping{};
    std::optional<std::string> payment_method_type{};
    std::optional<std::string> payment_method{};
    std::optional<std::string> payment_method_data{};
    std::optional<std::string> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> client_secret{};
    std::optional<std::string> return_url{};
    uuids::uuid authentication_id{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Sender>::audit_metadata(),
            core::behavior::Query<Sender>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &Sender::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"company_name", &Sender::company_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"address", &Sender::address, serde::FieldOptions{}>{},
                serde::FieldMeta<"email", &Sender::email, serde::FieldOptions{}>{},
                serde::FieldMeta<"phone", &Sender::phone, serde::FieldOptions{}>{},
                serde::FieldMeta<"reference_id", &Sender::reference_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"source_of_funds", &Sender::source_of_funds, serde::FieldOptions{}>{},
                serde::FieldMeta<"first_name", &Sender::first_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"last_name", &Sender::last_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"date_of_birth", &Sender::date_of_birth, serde::FieldOptions{}>{},
                serde::FieldMeta<"number", &Sender::number, serde::FieldOptions{}>{},
                serde::FieldMeta<"country_code", &Sender::country_code, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Sender::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "count",
                    &Sender::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Sender::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Sender::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Sender::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Sender::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Sender::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Sender::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Sender::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Sender::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Sender::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Sender::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Sender::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Sender::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Sender::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Sender::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Sender::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Sender::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Sender::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Sender::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Sender::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Sender::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "name",
                    &Sender::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Sender::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Sender::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Sender::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Sender::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Sender::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Sender::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Sender::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Sender::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Sender::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Sender::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Sender::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "individual_sender_details";
    }
};

} // namespace app::dto::sender
