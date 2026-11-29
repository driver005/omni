module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:customers;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::model::customers {

class AddressDetailsValue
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

class CustomerIdValue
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

class CustomerListLimitValue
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

class DescriptionValue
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

class DocumentKindValue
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

class EmailValue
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

class MerchantIdValue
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

class OptionalEncryptableEmailValue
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

class OptionalEncryptableNameValue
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

class OptionalEncryptablePhoneValue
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

class OptionalEncryptableSecretStringValue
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

class TimeRangeValue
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

class CustomerDeleteResponse
{
public:
    void set_customer_id(CustomerIdValue value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const CustomerIdValue& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_customer_deleted(bool value)
    {
        customer_deleted = std::move(value);
    }

    [[nodiscard]] const bool& get_customer_deleted() const noexcept
    {
        return customer_deleted;
    }

    void set_address_deleted(bool value)
    {
        address_deleted = std::move(value);
    }

    [[nodiscard]] const bool& get_address_deleted() const noexcept
    {
        return address_deleted;
    }

    void set_payment_methods_deleted(bool value)
    {
        payment_methods_deleted = std::move(value);
    }

    [[nodiscard]] const bool& get_payment_methods_deleted() const noexcept
    {
        return payment_methods_deleted;
    }

    CustomerIdValue customer_id{};
    bool customer_deleted{};
    bool address_deleted{};
    bool payment_methods_deleted{};
};

class CustomerDocumentDetails
{
public:
    void set_document_type(DocumentKindValue value)
    {
        document_type = std::move(value);
    }

    [[nodiscard]] const DocumentKindValue& get_document_type() const noexcept
    {
        return document_type;
    }

    void set_document_number(std::string value)
    {
        document_number = std::move(value);
    }

    [[nodiscard]] const std::string& get_document_number() const noexcept
    {
        return document_number;
    }

    DocumentKindValue document_type{};
    std::string document_number{};
};

class CustomerListRequest
{
public:
    void set_offset(std::optional<std::uint32_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_limit(std::optional<std::uint16_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint16_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    std::optional<CustomerIdValue> customer_id{};
    std::optional<std::uint16_t> limit{};
    std::optional<std::uint32_t> offset{};
};

class CustomerListRequestWithConstraints
{
public:
    void set_offset(std::optional<std::uint32_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_limit(std::optional<CustomerListLimitValue> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerListLimitValue>& get_limit() const noexcept
    {
        return limit;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_time_range(std::optional<TimeRangeValue> value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeRangeValue>& get_time_range() const noexcept
    {
        return time_range;
    }

    std::optional<CustomerIdValue> customer_id{};
    std::optional<CustomerListLimitValue> limit{};
    std::optional<TimeRangeValue> time_range{};
    std::optional<std::uint32_t> offset{};
};

class CustomerRequest
{
public:
    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_name(std::optional<std::string> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_name() const noexcept
    {
        return name;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_phone(std::optional<std::string> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone() const noexcept
    {
        return phone;
    }

    void set_description(std::optional<DescriptionValue> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<DescriptionValue>& get_description() const noexcept
    {
        return description;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_address(std::optional<AddressDetailsValue> value)
    {
        address = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressDetailsValue>& get_address() const noexcept
    {
        return address;
    }

    void set_metadata(std::optional<SecretSerdeValueValue> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_tax_registration_id(std::optional<std::string> value)
    {
        tax_registration_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_tax_registration_id() const noexcept
    {
        return tax_registration_id;
    }

    void set_document_details(std::optional<CustomerDocumentDetails> value)
    {
        document_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDocumentDetails>&
    get_document_details() const noexcept
    {
        return document_details;
    }

    std::optional<CustomerIdValue> customer_id{};
    MerchantIdValue merchant_id{};
    std::optional<std::string> name{};
    std::optional<EmailValue> email{};
    std::optional<std::string> phone{};
    std::optional<DescriptionValue> description{};
    std::optional<std::string> phone_country_code{};
    std::optional<AddressDetailsValue> address{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::optional<std::string> tax_registration_id{};
    std::optional<CustomerDocumentDetails> document_details{};
};

class CustomerResponse
{
public:
    void set_customer_id(CustomerIdValue value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const CustomerIdValue& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_name(OptionalEncryptableNameValue value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableNameValue& get_name() const noexcept
    {
        return name;
    }

    void set_email(OptionalEncryptableEmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableEmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_phone(OptionalEncryptablePhoneValue value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptablePhoneValue& get_phone() const noexcept
    {
        return phone;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_description(std::optional<DescriptionValue> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<DescriptionValue>& get_description() const noexcept
    {
        return description;
    }

    void set_address(std::optional<AddressDetailsValue> value)
    {
        address = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressDetailsValue>& get_address() const noexcept
    {
        return address;
    }

    void set_created_at(PrimitiveDateTimeValue value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created_at() const noexcept
    {
        return created_at;
    }

    void set_metadata(std::optional<SecretSerdeValueValue> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_default_payment_method_id(std::optional<std::string> value)
    {
        default_payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_default_payment_method_id() const noexcept
    {
        return default_payment_method_id;
    }

    void set_tax_registration_id(OptionalEncryptableSecretStringValue value)
    {
        tax_registration_id = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableSecretStringValue&
    get_tax_registration_id() const noexcept
    {
        return tax_registration_id;
    }

    void set_document_details(std::optional<CustomerDocumentDetails> value)
    {
        document_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDocumentDetails>&
    get_document_details() const noexcept
    {
        return document_details;
    }

    CustomerIdValue customer_id{};
    OptionalEncryptableNameValue name{};
    OptionalEncryptableEmailValue email{};
    OptionalEncryptablePhoneValue phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<DescriptionValue> description{};
    std::optional<AddressDetailsValue> address{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::optional<std::string> default_payment_method_id{};
    OptionalEncryptableSecretStringValue tax_registration_id{};
    std::optional<CustomerDocumentDetails> document_details{};
    PrimitiveDateTimeValue created_at{};
};

class CustomerUpdateRequest
{
public:
    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_name(std::optional<std::string> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_name() const noexcept
    {
        return name;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_phone(std::optional<std::string> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone() const noexcept
    {
        return phone;
    }

    void set_description(std::optional<DescriptionValue> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<DescriptionValue>& get_description() const noexcept
    {
        return description;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_address(std::optional<AddressDetailsValue> value)
    {
        address = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressDetailsValue>& get_address() const noexcept
    {
        return address;
    }

    void set_metadata(std::optional<SecretSerdeValueValue> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_tax_registration_id(std::optional<std::string> value)
    {
        tax_registration_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_tax_registration_id() const noexcept
    {
        return tax_registration_id;
    }

    void set_document_details(std::optional<CustomerDocumentDetails> value)
    {
        document_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDocumentDetails>&
    get_document_details() const noexcept
    {
        return document_details;
    }

    MerchantIdValue merchant_id{};
    std::optional<std::string> name{};
    std::optional<EmailValue> email{};
    std::optional<std::string> phone{};
    std::optional<DescriptionValue> description{};
    std::optional<std::string> phone_country_code{};
    std::optional<AddressDetailsValue> address{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::optional<std::string> tax_registration_id{};
    std::optional<CustomerDocumentDetails> document_details{};
};

class CustomerListResponse
{
public:
    void set_data(std::vector<CustomerResponse> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<CustomerResponse>& get_data() const noexcept
    {
        return data;
    }

    void set_total_count(std::size_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_total_count() const noexcept
    {
        return total_count;
    }

    std::vector<CustomerResponse> data{};
    std::size_t total_count{};
};

class CustomerUpdateRequestInternal
{
public:
    void set_customer_id(CustomerIdValue value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const CustomerIdValue& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_request(CustomerUpdateRequest value)
    {
        request = std::move(value);
    }

    [[nodiscard]] const CustomerUpdateRequest& get_request() const noexcept
    {
        return request;
    }

    CustomerIdValue customer_id{};
    CustomerUpdateRequest request{};
};

// ─────────────────────────────────────────────────────────────────────────────
// Upstream-faithful wire DTOs.
//
// These mirror `api_models::customers` (docs/hyperswitch/crates/api_models/src/customers.rs)
// and `api_models::payments::AddressDetails` (payments.rs:6837-6879). Scalars are plain
// strings so `rfl::json::write` emits upstream JSON shapes; the legacy `*Value` wrapper
// types above would emit `{"value": ...}` and are therefore not used on the wire.
// `serde::RawJson` is used for arbitrary JSON objects (metadata / connector ids).
// ─────────────────────────────────────────────────────────────────────────────

class CustomerDocumentDetailsWire
{
public:
    void set_document_type(std::string value)
    {
        document_type = std::move(value);
    }

    [[nodiscard]] const std::string& get_document_type() const noexcept
    {
        return document_type;
    }

    void set_document_number(std::string value)
    {
        document_number = std::move(value);
    }

    [[nodiscard]] const std::string& get_document_number() const noexcept
    {
        return document_number;
    }

    std::string document_type{};
    std::string document_number{};
};

/** @brief Upstream `api_models::payments::AddressDetails` (payments.rs:6837-6879). */
class CustomerAddressDetails
{
public:
    void set_city(std::optional<std::string> value)
    {
        city = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_city() const noexcept
    {
        return city;
    }

    void set_country(std::optional<std::string> value)
    {
        country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_country() const noexcept
    {
        return country;
    }

    void set_line1(std::optional<std::string> value)
    {
        line1 = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_line1() const noexcept
    {
        return line1;
    }

    void set_line2(std::optional<std::string> value)
    {
        line2 = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_line2() const noexcept
    {
        return line2;
    }

    void set_line3(std::optional<std::string> value)
    {
        line3 = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_line3() const noexcept
    {
        return line3;
    }

    void set_zip(std::optional<std::string> value)
    {
        zip = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_zip() const noexcept
    {
        return zip;
    }

    void set_state(std::optional<std::string> value)
    {
        state = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_state() const noexcept
    {
        return state;
    }

    void set_first_name(std::optional<std::string> value)
    {
        first_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_first_name() const noexcept
    {
        return first_name;
    }

    void set_last_name(std::optional<std::string> value)
    {
        last_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_last_name() const noexcept
    {
        return last_name;
    }

    void set_origin_zip(std::optional<std::string> value)
    {
        origin_zip = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_origin_zip() const noexcept
    {
        return origin_zip;
    }

    std::optional<std::string> city{};
    std::optional<std::string> country{};
    std::optional<std::string> line1{};
    std::optional<std::string> line2{};
    std::optional<std::string> line3{};
    std::optional<std::string> zip{};
    std::optional<std::string> state{};
    std::optional<std::string> first_name{};
    std::optional<std::string> last_name{};
    std::optional<std::string> origin_zip{};
};

/** @brief Upstream `common_utils::types::TimeRange` (types.rs:813-822); query keys are
 *  `start_time`/`end_time` with `startTime`/`endTime` aliases. */
class CustomerTimeRange
{
public:
    void set_start_time(std::string value)
    {
        start_time = std::move(value);
    }

    [[nodiscard]] const std::string& get_start_time() const noexcept
    {
        return start_time;
    }

    void set_end_time(std::optional<std::string> value)
    {
        end_time = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_end_time() const noexcept
    {
        return end_time;
    }

    std::optional<std::string> end_time{};
    std::string start_time{};
};

/** @brief Upstream `api_models::customers::CustomerRequest` (customers.rs:23-70 / 129-165). */
class CustomerCreateRequestWire
{
public:
    void set_customer_id(std::optional<std::string> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_merchant_reference_id(std::optional<std::string> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_name(std::optional<std::string> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_name() const noexcept
    {
        return name;
    }

    void set_email(std::optional<std::string> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_email() const noexcept
    {
        return email;
    }

    void set_phone(std::optional<std::string> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone() const noexcept
    {
        return phone;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_address(std::optional<CustomerAddressDetails> value)
    {
        address = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAddressDetails>& get_address() const noexcept
    {
        return address;
    }

    void set_default_billing_address(std::optional<CustomerAddressDetails> value)
    {
        default_billing_address = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAddressDetails>&
    get_default_billing_address() const noexcept
    {
        return default_billing_address;
    }

    void set_default_shipping_address(std::optional<CustomerAddressDetails> value)
    {
        default_shipping_address = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAddressDetails>&
    get_default_shipping_address() const noexcept
    {
        return default_shipping_address;
    }

    void set_metadata(std::optional<serde::RawJson> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::RawJson>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_tax_registration_id(std::optional<std::string> value)
    {
        tax_registration_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_tax_registration_id() const noexcept
    {
        return tax_registration_id;
    }

    void set_document_details(std::optional<CustomerDocumentDetailsWire> value)
    {
        document_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDocumentDetailsWire>&
    get_document_details() const noexcept
    {
        return document_details;
    }

    void set_default_payment_method_id(std::optional<std::string> value)
    {
        default_payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_default_payment_method_id() const noexcept
    {
        return default_payment_method_id;
    }

    void set_merchant_id(std::optional<std::string> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    std::optional<std::string> customer_id{};
    std::optional<std::string> merchant_reference_id{};
    std::optional<std::string> name{};
    std::optional<std::string> email{};
    std::optional<std::string> phone{};
    std::optional<std::string> description{};
    std::optional<std::string> phone_country_code{};
    std::optional<CustomerAddressDetails> address{};
    std::optional<CustomerAddressDetails> default_billing_address{};
    std::optional<CustomerAddressDetails> default_shipping_address{};
    std::optional<serde::RawJson> metadata{};
    std::optional<std::string> tax_registration_id{};
    std::optional<CustomerDocumentDetailsWire> document_details{};
    std::optional<std::string> default_payment_method_id{};
    std::optional<std::string> merchant_id{};
};

/** @brief Upstream `api_models::customers::CustomerUpdateRequest` (customers.rs:366-456). */
class CustomerUpdateRequestWire
{
public:
    void set_name(std::optional<std::string> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_name() const noexcept
    {
        return name;
    }

    void set_email(std::optional<std::string> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_email() const noexcept
    {
        return email;
    }

    void set_phone(std::optional<std::string> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone() const noexcept
    {
        return phone;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_address(std::optional<CustomerAddressDetails> value)
    {
        address = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAddressDetails>& get_address() const noexcept
    {
        return address;
    }

    void set_default_billing_address(std::optional<CustomerAddressDetails> value)
    {
        default_billing_address = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAddressDetails>&
    get_default_billing_address() const noexcept
    {
        return default_billing_address;
    }

    void set_default_shipping_address(std::optional<CustomerAddressDetails> value)
    {
        default_shipping_address = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAddressDetails>&
    get_default_shipping_address() const noexcept
    {
        return default_shipping_address;
    }

    void set_metadata(std::optional<serde::RawJson> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::RawJson>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_tax_registration_id(std::optional<std::string> value)
    {
        tax_registration_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_tax_registration_id() const noexcept
    {
        return tax_registration_id;
    }

    void set_document_details(std::optional<CustomerDocumentDetailsWire> value)
    {
        document_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDocumentDetailsWire>&
    get_document_details() const noexcept
    {
        return document_details;
    }

    void set_default_payment_method_id(std::optional<std::string> value)
    {
        default_payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_default_payment_method_id() const noexcept
    {
        return default_payment_method_id;
    }

    void set_merchant_id(std::optional<std::string> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    std::optional<std::string> name{};
    std::optional<std::string> email{};
    std::optional<std::string> phone{};
    std::optional<std::string> description{};
    std::optional<std::string> phone_country_code{};
    std::optional<CustomerAddressDetails> address{};
    std::optional<CustomerAddressDetails> default_billing_address{};
    std::optional<CustomerAddressDetails> default_shipping_address{};
    std::optional<serde::RawJson> metadata{};
    std::optional<std::string> tax_registration_id{};
    std::optional<CustomerDocumentDetailsWire> document_details{};
    std::optional<std::string> default_payment_method_id{};
    std::optional<std::string> merchant_id{};
};

/** @brief Upstream `customers::CustomerListRequest` (customers.rs:74-84). */
class CustomerListRequestWire
{
public:
    void set_offset(std::optional<std::uint32_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_limit(std::optional<std::uint16_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint16_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_customer_id(std::optional<std::string> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    std::optional<std::string> customer_id{};
    std::optional<std::uint16_t> limit{};
    std::optional<std::uint32_t> offset{};
};

/** @brief Upstream `customers::CustomerListRequestWithConstraints` (customers.rs:87-99). */
class CustomerListConstraintsRequestWire
{
public:
    void set_offset(std::optional<std::uint32_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_limit(std::optional<std::string> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_limit() const noexcept
    {
        return limit;
    }

    void set_customer_id(std::optional<std::string> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_time_range(std::optional<CustomerTimeRange> value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerTimeRange>& get_time_range() const noexcept
    {
        return time_range;
    }

    std::optional<std::string> customer_id{};
    std::optional<CustomerTimeRange> time_range{};
    std::optional<std::string> limit{};
    std::optional<std::uint32_t> offset{};
};

/** @brief Upstream v1 `customers::CustomerResponse` (customers.rs:189-241). */
class CustomerResponseV1Wire
{
public:
    void set_customer_id(std::string value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_name(std::optional<std::string> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_name() const noexcept
    {
        return name;
    }

    void set_email(std::optional<std::string> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_email() const noexcept
    {
        return email;
    }

    void set_phone(std::optional<std::string> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone() const noexcept
    {
        return phone;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_address(std::optional<CustomerAddressDetails> value)
    {
        address = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAddressDetails>& get_address() const noexcept
    {
        return address;
    }

    void set_created_at(std::string value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const std::string& get_created_at() const noexcept
    {
        return created_at;
    }

    void set_metadata(std::optional<serde::RawJson> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::RawJson>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_default_payment_method_id(std::optional<std::string> value)
    {
        default_payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_default_payment_method_id() const noexcept
    {
        return default_payment_method_id;
    }

    void set_tax_registration_id(std::optional<std::string> value)
    {
        tax_registration_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_tax_registration_id() const noexcept
    {
        return tax_registration_id;
    }

    void set_document_details(std::optional<CustomerDocumentDetailsWire> value)
    {
        document_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDocumentDetailsWire>&
    get_document_details() const noexcept
    {
        return document_details;
    }

    std::string customer_id{};
    std::optional<std::string> name{};
    std::optional<std::string> email{};
    std::optional<std::string> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<std::string> description{};
    std::optional<CustomerAddressDetails> address{};
    std::optional<serde::RawJson> metadata{};
    std::optional<std::string> default_payment_method_id{};
    std::optional<std::string> tax_registration_id{};
    std::optional<CustomerDocumentDetailsWire> document_details{};
    std::string created_at{};
};

/** @brief Upstream v2 `customers::CustomerResponse` (customers.rs:252-306). */
class CustomerResponseV2Wire
{
public:
    void set_id(std::string value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::string& get_id() const noexcept
    {
        return id;
    }

    void set_merchant_reference_id(std::optional<std::string> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_connector_customer_ids(std::optional<serde::RawJson> value)
    {
        connector_customer_ids = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::RawJson>& get_connector_customer_ids() const noexcept
    {
        return connector_customer_ids;
    }

    void set_name(std::optional<std::string> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_name() const noexcept
    {
        return name;
    }

    void set_email(std::optional<std::string> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_email() const noexcept
    {
        return email;
    }

    void set_phone(std::optional<std::string> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone() const noexcept
    {
        return phone;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_default_billing_address(std::optional<CustomerAddressDetails> value)
    {
        default_billing_address = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAddressDetails>&
    get_default_billing_address() const noexcept
    {
        return default_billing_address;
    }

    void set_default_shipping_address(std::optional<CustomerAddressDetails> value)
    {
        default_shipping_address = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAddressDetails>&
    get_default_shipping_address() const noexcept
    {
        return default_shipping_address;
    }

    void set_created_at(std::string value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const std::string& get_created_at() const noexcept
    {
        return created_at;
    }

    void set_metadata(std::optional<serde::RawJson> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::RawJson>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_default_payment_method_id(std::optional<std::string> value)
    {
        default_payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_default_payment_method_id() const noexcept
    {
        return default_payment_method_id;
    }

    void set_tax_registration_id(std::optional<std::string> value)
    {
        tax_registration_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_tax_registration_id() const noexcept
    {
        return tax_registration_id;
    }

    void set_document_details(std::optional<CustomerDocumentDetailsWire> value)
    {
        document_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDocumentDetailsWire>&
    get_document_details() const noexcept
    {
        return document_details;
    }

    std::optional<std::string> merchant_reference_id{};
    std::optional<serde::RawJson> connector_customer_ids{};
    std::optional<std::string> name{};
    std::optional<std::string> email{};
    std::optional<std::string> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<std::string> description{};
    std::optional<CustomerAddressDetails> default_billing_address{};
    std::optional<CustomerAddressDetails> default_shipping_address{};
    std::optional<serde::RawJson> metadata{};
    std::optional<std::string> default_payment_method_id{};
    std::optional<std::string> tax_registration_id{};
    std::optional<CustomerDocumentDetailsWire> document_details{};
    std::string created_at{};
    std::string id{};
};

/** @brief Upstream v1 `CustomerDeleteResponse` (customers.rs:318-335). */
class CustomerDeleteResponseV1Wire
{
public:
    void set_customer_id(std::string value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_customer_deleted(bool value)
    {
        customer_deleted = value;
    }

    [[nodiscard]] bool get_customer_deleted() const noexcept
    {
        return customer_deleted;
    }

    void set_address_deleted(bool value)
    {
        address_deleted = value;
    }

    [[nodiscard]] bool get_address_deleted() const noexcept
    {
        return address_deleted;
    }

    void set_payment_methods_deleted(bool value)
    {
        payment_methods_deleted = value;
    }

    [[nodiscard]] bool get_payment_methods_deleted() const noexcept
    {
        return payment_methods_deleted;
    }

    std::string customer_id{};
    bool customer_deleted{};
    bool address_deleted{};
    bool payment_methods_deleted{};
};

/** @brief Upstream v2 `CustomerDeleteResponse` (customers.rs:339-360). */
class CustomerDeleteResponseV2Wire
{
public:
    void set_id(std::string value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::string& get_id() const noexcept
    {
        return id;
    }

    void set_merchant_reference_id(std::optional<std::string> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_customer_deleted(bool value)
    {
        customer_deleted = value;
    }

    [[nodiscard]] bool get_customer_deleted() const noexcept
    {
        return customer_deleted;
    }

    void set_address_deleted(bool value)
    {
        address_deleted = value;
    }

    [[nodiscard]] bool get_address_deleted() const noexcept
    {
        return address_deleted;
    }

    void set_payment_methods_deleted(bool value)
    {
        payment_methods_deleted = value;
    }

    [[nodiscard]] bool get_payment_methods_deleted() const noexcept
    {
        return payment_methods_deleted;
    }

    std::optional<std::string> merchant_reference_id{};
    bool customer_deleted{};
    bool address_deleted{};
    bool payment_methods_deleted{};
    std::string id{};
};

class CustomerListResponseV1Wire
{
public:
    void set_data(std::vector<CustomerResponseV1Wire> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<CustomerResponseV1Wire>& get_data() const noexcept
    {
        return data;
    }

    void set_total_count(std::size_t value)
    {
        total_count = value;
    }

    [[nodiscard]] std::size_t get_total_count() const noexcept
    {
        return total_count;
    }

    std::vector<CustomerResponseV1Wire> data{};
    std::size_t total_count{};
};

class CustomerListResponseV2Wire
{
public:
    void set_data(std::vector<CustomerResponseV2Wire> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<CustomerResponseV2Wire>& get_data() const noexcept
    {
        return data;
    }

    void set_total_count(std::size_t value)
    {
        total_count = value;
    }

    [[nodiscard]] std::size_t get_total_count() const noexcept
    {
        return total_count;
    }

    std::vector<CustomerResponseV2Wire> data{};
    std::size_t total_count{};
};

/** @brief Upstream `api_models::customers::migrate` DTOs (migrate.rs:5-37). */
class CustomerGlobalIdMigrationRowResult
{
public:
    void set_row_number(std::size_t value)
    {
        row_number = value;
    }

    [[nodiscard]] std::size_t get_row_number() const noexcept
    {
        return row_number;
    }

    void set_merchant_id(std::optional<std::string> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_customer_id(std::optional<std::string> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_status(std::string value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::string& get_status() const noexcept
    {
        return status;
    }

    void set_old_id(std::optional<std::string> value)
    {
        old_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_old_id() const noexcept
    {
        return old_id;
    }

    void set_new_id(std::optional<std::string> value)
    {
        new_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_new_id() const noexcept
    {
        return new_id;
    }

    void set_message(std::string value)
    {
        message = std::move(value);
    }

    [[nodiscard]] const std::string& get_message() const noexcept
    {
        return message;
    }

    std::size_t row_number{};
    std::optional<std::string> merchant_id{};
    std::optional<std::string> customer_id{};
    std::string status{};
    std::optional<std::string> old_id{};
    std::optional<std::string> new_id{};
    std::string message{};
};

class CustomerGlobalIdMigrationResponse
{
public:
    void set_total_rows(std::size_t value)
    {
        total_rows = value;
    }

    [[nodiscard]] std::size_t get_total_rows() const noexcept
    {
        return total_rows;
    }

    void set_updated_count(std::size_t value)
    {
        updated_count = value;
    }

    [[nodiscard]] std::size_t get_updated_count() const noexcept
    {
        return updated_count;
    }

    void set_skipped_count(std::size_t value)
    {
        skipped_count = value;
    }

    [[nodiscard]] std::size_t get_skipped_count() const noexcept
    {
        return skipped_count;
    }

    void set_failed_count(std::size_t value)
    {
        failed_count = value;
    }

    [[nodiscard]] std::size_t get_failed_count() const noexcept
    {
        return failed_count;
    }

    void set_results(std::vector<CustomerGlobalIdMigrationRowResult> value)
    {
        results = std::move(value);
    }

    [[nodiscard]] const std::vector<CustomerGlobalIdMigrationRowResult>&
    get_results() const noexcept
    {
        return results;
    }

    std::size_t total_rows{};
    std::size_t updated_count{};
    std::size_t skipped_count{};
    std::size_t failed_count{};
    std::vector<CustomerGlobalIdMigrationRowResult> results{};
};

// ─── unified model ───

class Customers : public core::behavior::Query<Customers>
{
public:
    std::string value{};
    std::optional<uuids::uuid> customer_id{};
    bool customer_deleted{};
    bool address_deleted{};
    bool payment_methods_deleted{};
    SecretSerdeValueValue document_type{};
    std::string document_number{};
    std::optional<uuids::uuid> merchant_id{};
    std::optional<SecretSerdeValueValue> name{};
    std::optional<SecretSerdeValueValue> email{};
    std::optional<SecretSerdeValueValue> phone{};
    std::optional<SecretSerdeValueValue> description{};
    std::optional<std::string> phone_country_code{};
    std::optional<AddressDetailsValue> address{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::optional<uuids::uuid> tax_registration_id{};
    std::optional<CustomerDocumentDetails> document_details{};
    std::optional<std::string> default_payment_method_id{};
    std::vector<serde::Value> data{};
    std::size_t total_count{};
    CustomerUpdateRequest request{};
    std::optional<std::string> city{};
    std::optional<std::string> country{};
    std::optional<std::string> line1{};
    std::optional<std::string> line2{};
    std::optional<std::string> line3{};
    std::optional<std::string> zip{};
    std::optional<std::string> state{};
    std::optional<std::string> first_name{};
    std::optional<std::string> last_name{};
    std::optional<std::string> origin_zip{};
    std::optional<std::string> merchant_reference_id{};
    std::optional<CustomerAddressDetails> default_billing_address{};
    std::optional<CustomerAddressDetails> default_shipping_address{};
    std::optional<serde::RawJson> connector_customer_ids{};
    std::size_t row_number{};
    std::string status{};
    std::optional<std::string> old_id{};
    std::optional<std::string> new_id{};
    std::string message{};
    std::size_t total_rows{};
    std::size_t updated_count{};
    std::size_t skipped_count{};
    std::size_t failed_count{};
    std::vector<CustomerGlobalIdMigrationRowResult> results{};

    /** @brief Reflection source; every entry names a plain public data member. */
    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Customers>::audit_metadata(),
            core::behavior::Query<Customers>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &Customers::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"customer_id", &Customers::customer_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_deleted",
                    &Customers::customer_deleted,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "address_deleted",
                    &Customers::address_deleted,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_methods_deleted",
                    &Customers::payment_methods_deleted,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"document_type", &Customers::document_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "document_number",
                    &Customers::document_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &Customers::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &Customers::name, serde::FieldOptions{}>{},
                serde::FieldMeta<"email", &Customers::email, serde::FieldOptions{}>{},
                serde::FieldMeta<"phone", &Customers::phone, serde::FieldOptions{}>{},
                serde::FieldMeta<"description", &Customers::description, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Customers::phone_country_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"address", &Customers::address, serde::FieldOptions{}>{},
                serde::FieldMeta<"metadata", &Customers::metadata, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "tax_registration_id",
                    &Customers::tax_registration_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "document_details",
                    &Customers::document_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_payment_method_id",
                    &Customers::default_payment_method_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"data", &Customers::data, serde::FieldOptions{}>{},
                serde::FieldMeta<"total_count", &Customers::total_count, serde::FieldOptions{}>{},
                serde::FieldMeta<"request", &Customers::request, serde::FieldOptions{}>{},
                serde::FieldMeta<"city", &Customers::city, serde::FieldOptions{}>{},
                serde::FieldMeta<"country", &Customers::country, serde::FieldOptions{}>{},
                serde::FieldMeta<"line1", &Customers::line1, serde::FieldOptions{}>{},
                serde::FieldMeta<"line2", &Customers::line2, serde::FieldOptions{}>{},
                serde::FieldMeta<"line3", &Customers::line3, serde::FieldOptions{}>{},
                serde::FieldMeta<"zip", &Customers::zip, serde::FieldOptions{}>{},
                serde::FieldMeta<"state", &Customers::state, serde::FieldOptions{}>{},
                serde::FieldMeta<"first_name", &Customers::first_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"last_name", &Customers::last_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"origin_zip", &Customers::origin_zip, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Customers::merchant_reference_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_billing_address",
                    &Customers::default_billing_address,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_shipping_address",
                    &Customers::default_shipping_address,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_customer_ids",
                    &Customers::connector_customer_ids,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"row_number", &Customers::row_number, serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Customers::status, serde::FieldOptions{}>{},
                serde::FieldMeta<"old_id", &Customers::old_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"new_id", &Customers::new_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"message", &Customers::message, serde::FieldOptions{}>{},
                serde::FieldMeta<"total_rows", &Customers::total_rows, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"updated_count", &Customers::updated_count, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"skipped_count", &Customers::skipped_count, serde::FieldOptions{}>{},
                serde::FieldMeta<"failed_count", &Customers::failed_count, serde::FieldOptions{}>{},
                serde::FieldMeta<"results", &Customers::results, serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "customer_document_details";
    }
};

} // namespace app::model::customers
