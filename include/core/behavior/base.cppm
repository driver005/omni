export module core_behavior;

// Public surface: Behavior<T>, the composed Serializer<T>, and the PostgREST
// Resource<T> template with its query/error helpers.
// Implementations live in the :behavior and :serializer interface partitions.

export import :behavior;
export import :serializer;
export import :policy;
export import :outcome;
export import :rest_query;
export import :rest_error;
export import :postgrest;
