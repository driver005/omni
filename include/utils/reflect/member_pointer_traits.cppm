export module utils_reflect:member_pointer_traits;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace utils::reflect {

/** @brief Decomposes `V C::*` into its owner and value types. */
template<typename>
class MemberPointerTraits;

template<typename C, typename V>
class MemberPointerTraits<V C::*>
{
    public:
    using class_t = C;
    using value_t = std::remove_cv_t<V>;
};

} // namespace utils::reflect

#ifdef CONGELADO_TEST
namespace utils::reflect::tests {
using namespace boost::ut;

class TraitsSample
{
    public:
    std::string label{};
};

suite<"utils_reflect_member_pointer_traits"> utils_reflect_member_pointer_traits_suite = []
{
    "extracts owner and value type"_test = []
    {
        using T = MemberPointerTraits<decltype(&TraitsSample::label)>;
        static_assert(std::same_as<T::class_t, TraitsSample>);
        static_assert(std::same_as<T::value_t, std::string>);
        expect(true);
    };
};

} // namespace utils::reflect::tests
#endif
