module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:mandates;

import core_serde;
import core_behavior;

import std;
import app_connector;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::model::mandates {

class CurrencyValue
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

class CustomerAcceptanceValue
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

class MandateId
{
public:
    void set_mandate_id(std::string value)
    {
        mandate_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_mandate_id() const noexcept
    {
        return mandate_id;
    }

    std::string mandate_id{};
};

class MandateStatusValue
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

class MinorUnitValue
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

class NetworkTokenValue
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

class PaymentIdValue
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

class PrimitiveDateTimeValue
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

class ProcessorPaymentTokenDetails
{
public:
    void set_card_exp_month(std::optional<std::string> value)
    {
        card_exp_month = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_exp_month() const noexcept
    {
        return card_exp_month;
    }

    void set_card_exp_year(std::optional<std::string> value)
    {
        card_exp_year = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_exp_year() const noexcept
    {
        return card_exp_year;
    }

    void set_network_transaction_id(std::optional<std::string> value)
    {
        network_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_transaction_id() const noexcept
    {
        return network_transaction_id;
    }

    void set_transaction_link_id(std::optional<std::string> value)
    {
        transaction_link_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_transaction_link_id() const noexcept
    {
        return transaction_link_id;
    }

    std::optional<std::string> card_exp_month{};
    std::optional<std::string> card_exp_year{};
    std::optional<std::string> network_transaction_id{};
    std::optional<std::string> transaction_link_id{};
};

class ProfileIdValue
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

class SecretSerdeValueValue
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

class CardWithLimitedData
{
public:
    void set_card_number(CardNumberValue value)
    {
        card_number = std::move(value);
    }

    [[nodiscard]] const CardNumberValue& get_card_number() const noexcept
    {
        return card_number;
    }

    void set_card_exp_month(std::optional<std::string> value)
    {
        card_exp_month = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_exp_month() const noexcept
    {
        return card_exp_month;
    }

    void set_card_exp_year(std::optional<std::string> value)
    {
        card_exp_year = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_exp_year() const noexcept
    {
        return card_exp_year;
    }

    void set_card_holder_name(std::optional<std::string> value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_eci(std::optional<std::string> value)
    {
        eci = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_eci() const noexcept
    {
        return eci;
    }

    void set_network_transaction_id(std::optional<std::string> value)
    {
        network_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_transaction_id() const noexcept
    {
        return network_transaction_id;
    }

    void set_transaction_link_id(std::optional<std::string> value)
    {
        transaction_link_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_transaction_link_id() const noexcept
    {
        return transaction_link_id;
    }

    CardNumberValue card_number{};
    std::optional<std::string> card_exp_month{};
    std::optional<std::string> card_exp_year{};
    std::optional<std::string> card_holder_name{};
    std::optional<std::string> eci{};
    std::optional<std::string> network_transaction_id{};
    std::optional<std::string> transaction_link_id{};
};

class MandateListConstraints
{
public:
    void set_limit(std::optional<std::int64_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(std::optional<std::int64_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_mandate_status(std::optional<MandateStatusValue> value)
    {
        mandate_status = std::move(value);
    }

    [[nodiscard]] const std::optional<MandateStatusValue>& get_mandate_status() const noexcept
    {
        return mandate_status;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_created_time(std::optional<PrimitiveDateTimeValue> value)
    {
        created_time = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_time() const noexcept
    {
        return created_time;
    }

    void set_created_time_lt(std::optional<PrimitiveDateTimeValue> value)
    {
        created_time_lt = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_time_lt() const noexcept
    {
        return created_time_lt;
    }

    void set_created_time_gt(std::optional<PrimitiveDateTimeValue> value)
    {
        created_time_gt = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_time_gt() const noexcept
    {
        return created_time_gt;
    }

    void set_created_time_lte(std::optional<PrimitiveDateTimeValue> value)
    {
        created_time_lte = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_time_lte() const noexcept
    {
        return created_time_lte;
    }

    void set_created_time_gte(std::optional<PrimitiveDateTimeValue> value)
    {
        created_time_gte = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_time_gte() const noexcept
    {
        return created_time_gte;
    }

    std::optional<MandateStatusValue> mandate_status{};
    std::optional<std::string> connector{};
    std::optional<PrimitiveDateTimeValue> created_time{};
    std::optional<PrimitiveDateTimeValue> created_time_lt{};
    std::optional<PrimitiveDateTimeValue> created_time_gt{};
    std::optional<PrimitiveDateTimeValue> created_time_lte{};
    std::optional<PrimitiveDateTimeValue> created_time_gte{};
    std::optional<std::int64_t> limit{};
    std::optional<std::int64_t> offset{};
};

class MandateRevokedResponse
{
public:
    void set_mandate_id(std::string value)
    {
        mandate_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_mandate_id() const noexcept
    {
        return mandate_id;
    }

    void set_status(MandateStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const MandateStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    std::string mandate_id{};
    MandateStatusValue status{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};

    // ── Exact v1 wire accessors (serde FieldDesc targets) ─────────────────────────
    // The upstream DTO (api_models/mandates.rs:17-33) serialises the newtype status
    // as a bare scalar and always emits error_code/error_message (Option -> null).
    // reflect-cpp would otherwise encode the status wrapper as {"value":...} and
    // drop the empty Options; these accessors keep the typed fields above while
    // giving the DTO an exact, serde-supported upstream wire shape.
    [[nodiscard]] const std::string& wire_status() const noexcept
    {
        return status.get_value();
    }

    [[nodiscard]] serde::RawJson wire_error_code() const
    {
        return serde::RawJson{error_code ? serde_quote(*error_code) : "null"};
    }

    [[nodiscard]] serde::RawJson wire_error_message() const
    {
        return serde::RawJson{error_message ? serde_quote(*error_message) : "null"};
    }

    void set_wire_status(std::string) {}

    void set_wire_error_code(serde::RawJson) {}

    void set_wire_error_message(serde::RawJson) {}

    /** @brief Minimal JSON string quoting for the (always-null on this route) error fields. */
    [[nodiscard]] static std::string serde_quote(std::string_view value)
    {
        std::string out{"\""};
        for (const char c: value) {
            if (c == '"' || c == '\\') {
                out.push_back('\\');
            }
            out.push_back(c);
        }
        out.push_back('"');
        return out;
    }
};

class NetworkTokenDetails
{
public:
    void set_network_token(NetworkTokenValue value)
    {
        network_token = std::move(value);
    }

    [[nodiscard]] const NetworkTokenValue& get_network_token() const noexcept
    {
        return network_token;
    }

    void set_token_exp_month(std::string value)
    {
        token_exp_month = std::move(value);
    }

    [[nodiscard]] const std::string& get_token_exp_month() const noexcept
    {
        return token_exp_month;
    }

    void set_token_exp_year(std::string value)
    {
        token_exp_year = std::move(value);
    }

    [[nodiscard]] const std::string& get_token_exp_year() const noexcept
    {
        return token_exp_year;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_type(std::optional<std::string> value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_type() const noexcept
    {
        return card_type;
    }

    void set_card_issuing_country(std::optional<std::string> value)
    {
        card_issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country() const noexcept
    {
        return card_issuing_country;
    }

    void set_bank_code(std::optional<std::string> value)
    {
        bank_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_bank_code() const noexcept
    {
        return bank_code;
    }

    void set_card_holder_name(std::optional<std::string> value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_nick_name(std::optional<std::string> value)
    {
        nick_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_nick_name() const noexcept
    {
        return nick_name;
    }

    void set_eci(std::optional<std::string> value)
    {
        eci = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_eci() const noexcept
    {
        return eci;
    }

    NetworkTokenValue network_token{};
    std::string token_exp_month{};
    std::string token_exp_year{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> bank_code{};
    std::optional<std::string> card_holder_name{};
    std::optional<std::string> card_issuer{};
    std::optional<std::string> nick_name{};
    std::optional<std::string> eci{};
};

class NetworkTransactionIdAndNetworkTokenDetails
{
public:
    void set_network_token(NetworkTokenValue value)
    {
        network_token = std::move(value);
    }

    [[nodiscard]] const NetworkTokenValue& get_network_token() const noexcept
    {
        return network_token;
    }

    void set_token_exp_month(std::string value)
    {
        token_exp_month = std::move(value);
    }

    [[nodiscard]] const std::string& get_token_exp_month() const noexcept
    {
        return token_exp_month;
    }

    void set_token_exp_year(std::string value)
    {
        token_exp_year = std::move(value);
    }

    [[nodiscard]] const std::string& get_token_exp_year() const noexcept
    {
        return token_exp_year;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_type(std::optional<std::string> value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_type() const noexcept
    {
        return card_type;
    }

    void set_card_issuing_country(std::optional<std::string> value)
    {
        card_issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country() const noexcept
    {
        return card_issuing_country;
    }

    void set_bank_code(std::optional<std::string> value)
    {
        bank_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_bank_code() const noexcept
    {
        return bank_code;
    }

    void set_card_holder_name(std::string value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_nick_name(std::optional<std::string> value)
    {
        nick_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_nick_name() const noexcept
    {
        return nick_name;
    }

    void set_eci(std::optional<std::string> value)
    {
        eci = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_eci() const noexcept
    {
        return eci;
    }

    void set_network_transaction_id(std::string value)
    {
        network_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_network_transaction_id() const noexcept
    {
        return network_transaction_id;
    }

    void set_transaction_link_id(std::optional<std::string> value)
    {
        transaction_link_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_transaction_link_id() const noexcept
    {
        return transaction_link_id;
    }

    NetworkTokenValue network_token{};
    std::string token_exp_month{};
    std::string token_exp_year{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> bank_code{};
    std::string card_holder_name{};
    std::optional<std::string> card_issuer{};
    std::optional<std::string> nick_name{};
    std::optional<std::string> eci{};
    std::string network_transaction_id{};
    std::optional<std::string> transaction_link_id{};
};

class ProcessorPaymentToken
{
public:
    void set_processor_payment_token(std::string value)
    {
        processor_payment_token = std::move(value);
    }

    [[nodiscard]] const std::string& get_processor_payment_token() const noexcept
    {
        return processor_payment_token;
    }

    void set_merchant_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_processor_payment_token_details(std::optional<ProcessorPaymentTokenDetails> value)
    {
        processor_payment_token_details = std::move(value);
    }

    [[nodiscard]] const std::optional<ProcessorPaymentTokenDetails>&
    get_processor_payment_token_details() const noexcept
    {
        return processor_payment_token_details;
    }

    std::string processor_payment_token{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    std::optional<ProcessorPaymentTokenDetails> processor_payment_token_details{};
};

class MandateResponse
{
public:
    void set_mandate_id(std::string value)
    {
        mandate_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_mandate_id() const noexcept
    {
        return mandate_id;
    }

    void set_payment_id(std::optional<PaymentIdValue> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIdValue>& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_amount(std::optional<MinorUnitValue> value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount() const noexcept
    {
        return amount;
    }

    void set_currency(std::optional<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_mandate_metadata(std::optional<SecretSerdeValueValue> value)
    {
        mandate_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_mandate_metadata() const noexcept
    {
        return mandate_metadata;
    }

    void set_status(MandateStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const MandateStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_payment_method_id(std::string value)
    {
        payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_method_id() const noexcept
    {
        return payment_method_id;
    }

    void set_payment_method(std::string value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::optional<std::string> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_card(std::optional<MandateCardDetails> value)
    {
        card = std::move(value);
    }

    [[nodiscard]] const std::optional<MandateCardDetails>& get_card() const noexcept
    {
        return card;
    }

    void set_customer_acceptance(std::optional<CustomerAcceptanceValue> value)
    {
        customer_acceptance = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAcceptanceValue>&
    get_customer_acceptance() const noexcept
    {
        return customer_acceptance;
    }

    std::string mandate_id{};
    std::optional<PaymentIdValue> payment_id{};
    std::optional<MinorUnitValue> amount{};
    std::optional<CurrencyValue> currency{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<SecretSerdeValueValue> mandate_metadata{};
    MandateStatusValue status{};
    std::string payment_method_id{};
    std::string payment_method{};
    std::optional<std::string> payment_method_type{};
    std::optional<MandateCardDetails> card{};
    std::optional<CustomerAcceptanceValue> customer_acceptance{};

    // ── Exact v1 wire accessors (serde FieldDesc targets) ─────────────────────────
    // `from_db_mandate` (router/src/types/api/mandates.rs:39-135) maps newtype
    // wrappers to bare scalars, omits the always-None amount/currency/profile_id/
    // mandate_metadata and the absent payment_id, and always emits card + the
    // customer_acceptance object. reflect-cpp would encode the wrappers as
    // {"value":...}; these accessors give the typed DTO an exact wire shape while
    // serde's empty-optional omission covers the upstream skip_serializing_if.
    [[nodiscard]] std::optional<std::string> wire_payment_id() const
    {
        return payment_id ? std::optional<std::string>{payment_id->get_value()} : std::nullopt;
    }

    [[nodiscard]] const std::string& wire_status() const noexcept
    {
        return status.get_value();
    }

    [[nodiscard]] serde::RawJson wire_card() const
    {
        return serde::RawJson{card_wire};
    }

    [[nodiscard]] serde::RawJson wire_customer_acceptance() const
    {
        return serde::RawJson{acceptance_wire};
    }

    void set_wire_payment_id(std::optional<std::string>) {}

    void set_wire_status(std::string) {}

    void set_wire_card(serde::RawJson) {}

    void set_wire_customer_acceptance(serde::RawJson) {}

    void set_card_wire(std::string value)
    {
        card_wire = std::move(value);
    }

    [[nodiscard]] const std::string& get_card_wire() const noexcept
    {
        return card_wire;
    }

    void set_acceptance_wire(std::string value)
    {
        acceptance_wire = std::move(value);
    }

    [[nodiscard]] const std::string& get_acceptance_wire() const noexcept
    {
        return acceptance_wire;
    }

    // Pre-rendered upstream JSON fragments for the two always-emitted object fields.
    std::string card_wire{"null"};
    std::string acceptance_wire{"{\"acceptance_type\":\"offline\",\"accepted_at\":null,"
                                "\"online\":{\"ip_address\":null,\"user_agent\":\"\"}}"};
};

class NetworkTokenWithVaultCardFallback
{
public:
    void set_network_token(NetworkTokenDetails value)
    {
        network_token = std::move(value);
    }

    [[nodiscard]] const NetworkTokenDetails& get_network_token() const noexcept
    {
        return network_token;
    }

    void set_network_transaction_id(std::string value)
    {
        network_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_network_transaction_id() const noexcept
    {
        return network_transaction_id;
    }

    void set_transaction_link_id(std::optional<std::string> value)
    {
        transaction_link_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_transaction_link_id() const noexcept
    {
        return transaction_link_id;
    }

    void set_vault_card_data(VaultCardData value)
    {
        vault_card_data = std::move(value);
    }

    [[nodiscard]] const VaultCardData& get_vault_card_data() const noexcept
    {
        return vault_card_data;
    }

    NetworkTokenDetails network_token{};
    std::string network_transaction_id{};
    std::optional<std::string> transaction_link_id{};
    VaultCardData vault_card_data{};
};


enum class RecurringDetails
{
    MandateId,
    PaymentMethodId,
    ProcessorPaymentToken,
    NetworkTransactionIdAndCardDetails,
    NetworkTransactionIdAndNetworkTokenDetails,
    NetworkTransactionIdAndDecryptedWalletTokenDetails,
    NetworkTransactionIdAndVaultCardDetails,
    CardWithLimitedData,
    NetworkTokenWithVaultCardFallback,
};

// ─── unified model ───

class Mandates : public core::behavior::Query<Mandates>
{
public:
    std::string value{};
    std::string mandate_id{};
    std::optional<std::string> card_exp_month{};
    std::optional<std::string> card_exp_year{};
    std::optional<uuids::uuid> network_transaction_id{};
    std::optional<std::string> transaction_link_id{};
    CardNumberValue card_number{};
    std::optional<std::string> card_holder_name{};
    std::optional<std::string> eci{};
    std::optional<MandateStatusValue> mandate_status{};
    std::optional<std::string> connector{};
    std::optional<PrimitiveDateTimeValue> created_time{};
    std::optional<PrimitiveDateTimeValue> created_time_lt{};
    std::optional<PrimitiveDateTimeValue> created_time_gt{};
    std::optional<PrimitiveDateTimeValue> created_time_lte{};
    std::optional<PrimitiveDateTimeValue> created_time_gte{};
    MandateStatusValue status{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    NetworkTokenValue network_token{};
    std::string token_exp_month{};
    std::string token_exp_year{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> bank_code{};
    std::optional<std::string> card_issuer{};
    std::optional<std::string> nick_name{};
    std::string processor_payment_token{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    std::optional<ProcessorPaymentTokenDetails> processor_payment_token_details{};
    std::optional<PaymentIdValue> payment_id{};
    std::optional<MinorUnitValue> amount{};
    std::optional<CurrencyValue> currency{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<SecretSerdeValueValue> mandate_metadata{};
    std::string payment_method_id{};
    std::string payment_method{};
    std::optional<std::string> payment_method_type{};
    std::optional<MandateCardDetails> card{};
    std::optional<CustomerAcceptanceValue> customer_acceptance{};
    std::string card_wire{};
    std::string acceptance_wire{};
    VaultCardData vault_card_data{};

    /** @brief Reflection source; every entry names a plain public data member. */
    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Mandates>::audit_metadata(),
            core::behavior::Query<Mandates>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &Mandates::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"mandate_id", &Mandates::mandate_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"card_exp_month", &Mandates::card_exp_month, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"card_exp_year", &Mandates::card_exp_year, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "network_transaction_id",
                    &Mandates::network_transaction_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_link_id",
                    &Mandates::transaction_link_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"card_number", &Mandates::card_number, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_holder_name",
                    &Mandates::card_holder_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"eci", &Mandates::eci, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"mandate_status", &Mandates::mandate_status, serde::FieldOptions{}>{},
                serde::FieldMeta<"connector", &Mandates::connector, serde::FieldOptions{}>{},
                serde::FieldMeta<"created_time", &Mandates::created_time, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "created_time_lt",
                    &Mandates::created_time_lt,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "created_time_gt",
                    &Mandates::created_time_gt,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "created_time_lte",
                    &Mandates::created_time_lte,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "created_time_gte",
                    &Mandates::created_time_gte,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Mandates::status, serde::FieldOptions{}>{},
                serde::FieldMeta<"error_code", &Mandates::error_code, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"error_message", &Mandates::error_message, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"network_token", &Mandates::network_token, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "token_exp_month",
                    &Mandates::token_exp_month,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"token_exp_year", &Mandates::token_exp_year, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_network", &Mandates::card_network, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_type", &Mandates::card_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_issuing_country",
                    &Mandates::card_issuing_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"bank_code", &Mandates::bank_code, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_issuer", &Mandates::card_issuer, serde::FieldOptions{}>{},
                serde::FieldMeta<"nick_name", &Mandates::nick_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "processor_payment_token",
                    &Mandates::processor_payment_token,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Mandates::merchant_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "processor_payment_token_details",
                    &Mandates::processor_payment_token_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_id", &Mandates::payment_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"amount", &Mandates::amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"currency", &Mandates::currency, serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &Mandates::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "mandate_metadata",
                    &Mandates::mandate_metadata,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_id",
                    &Mandates::payment_method_id,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_method", &Mandates::payment_method, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Mandates::payment_method_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"card", &Mandates::card, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_acceptance",
                    &Mandates::customer_acceptance,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"card_wire", &Mandates::card_wire, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acceptance_wire",
                    &Mandates::acceptance_wire,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "vault_card_data",
                    &Mandates::vault_card_data,
                    serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "mandate_id";
    }
};

} // namespace app::model::mandates
