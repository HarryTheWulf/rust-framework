# Upstream pull request descriptions

These fix branches start at `v0.2.0`. Copy the Markdown below for the branch under review.

## `inertia-ssr-url`

```markdown
## Summary

`INERTIA_SSR_URL` → `inertia.ssr_url` → `HttpGateway::url()`

## Motivation

[Laravel PHP 13.x documents running Inertia SSR as a separate process](https://laravel.com/php/docs/13.x/starter-kits#inertia-ssr). Its [Inertia adapter](https://github.com/inertiajs/inertia-laravel/blob/3.x/config/inertia.php) lets applications set `INERTIA_SSR_URL` when that process listens on a different address. Laravel Rust should offer the same control.

## Evidence

- **Before:** Set a non-default `INERTIA_SSR_URL` → `GET /` → the fixed address misses the test server.
  **After:** `ssr_uses_the_configured_production_server_url` passes: `GET /` includes markup from the server at the configured address.

## Merge Danger

**Door:** two-way

**Blast Radius:** SSR

The default URL and Vite hot-file precedence are unchanged.

## Test plan

* [x] Run the framework's workspace test suite with all features.
* [x] Render the patched scratch app against a different SSR port.
```

## `refresh-same-database`

```markdown
## Summary

`refresh_database` → match named connections by database → share the primary test slot and transaction.

## Motivation

[Laravel PHP 13.x documents transactional test isolation with `RefreshDatabase`](https://laravel.com/php/docs/13.x/database-testing#resetting-the-database-after-each-test). The [PHP implementation](https://github.com/laravel/framework/blob/13.x/src/Illuminate/Foundation/Testing/RefreshDatabase.php) lets tests specify `connectionsToTransact`; this change automatically matches aliases of the same refreshed database so a named reader can see the test's writes.

## Evidence

- **Before:** Insert via the default connection → query through a named alias → the alias cannot see the uncommitted row.
  **After:** `connections_to_the_same_sqlite_file_share_the_test_transaction` passes: the alias sees the row, the unrelated database does not, and the next test starts clean.

## Merge Danger

**Door:** two-way

**Blast Radius:** Tests

Matching aliases use the primary connection's credentials only in refreshed tests. This does not test production read-only permissions.

## Test plan

* [x] Run the framework's workspace test suite with all features.
* [x] Read a row through the patched scratch app's named PostgreSQL connection.
```
