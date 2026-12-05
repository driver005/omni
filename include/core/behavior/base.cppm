export module core_behavior;

// PostgREST-only surface: query parsing, predicates, specs, collection,
// serializers, handlers and the Resource<T> installer.

export import :rest_types;
export import :services;
export import :cache;
export import :idempotency;
export import :concurrency;
export import :scope;
export import :schema;
export import :audit_log;
export import :encryption;
export import :hooks;
export import :model;
export import :query_parser;
export import :path;
export import :error;
export import :serializer;
export import :predicates;
export import :spec_builder;
export import :collection;
export import :rule_query;
export import :list_handler;
export import :create_handler;
export import :read_handler;
export import :replace_handler;
export import :patch_handler;
export import :delete_handler;
export import :bulk_patch_handler;
export import :bulk_delete_handler;
export import :resource;
