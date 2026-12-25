#ifndef ZPXV_STD_H
#define ZPXV_STD_H

#include <stdint.h>
#include <stdbool.h>

// Filesystem & OS
bool fs_exists(const char* path);
const char* fs_read(const char* path);
bool fs_write(const char* path, const char* content);
const char* os_env(const char* name);
void os_sleep_ms(int32_t ms);

// String helpers
int32_t str_len(const char* s);
bool str_eq(const char* a, const char* b);
bool str_contains(const char* haystack, const char* needle);
const char* str_concat(const char* a, const char* b);

// HTTP Client (libcurl)
const char* http_get(const char* url);
const char* http_post_json(const char* url, const char* json, const char* auth_header);

// Minimal HTTP Server (POSIX sockets)
int32_t http_server_listen(int32_t port);
int32_t http_server_accept(int32_t server_fd);
const char* http_req_path(int32_t client_fd);
void http_respond_json(int32_t client_fd, int32_t status, const char* json_body);
void http_respond_html(int32_t client_fd, int32_t status, const char* html_body);
void http_close(int32_t fd);

// SQLite3
bool db_open(const char* path);
bool db_exec(const char* sql);
const char* db_query_text(const char* sql);
void db_close(void);

// Discord REST helper
bool discord_send_message(const char* token, const char* channel_id, const char* content);

#endif
