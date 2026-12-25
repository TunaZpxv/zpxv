#include "zpxv_std.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/socket.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include <curl/curl.h>
#include <sqlite3.h>

static char g_last_http_body[65536];
static char g_last_path[1024];
static char g_last_sql[16384];
static sqlite3* g_db = NULL;

struct CurlBuf {
    char* data;
    size_t size;
};

static size_t write_cb(void* ptr, size_t size, size_t nmemb, void* userp) {
    size_t total = size * nmemb;
    struct CurlBuf* buf = (struct CurlBuf*)userp;
    if (buf->size + total < sizeof(g_last_http_body) - 1) {
        memcpy(buf->data + buf->size, ptr, total);
        buf->size += total;
        buf->data[buf->size] = '\0';
    }
    return total;
}

bool fs_exists(const char* path) {
    return access(path, F_OK) == 0;
}

const char* fs_read(const char* path) {
    FILE* f = fopen(path, "rb");
    if (!f) return "";
    fseek(f, 0, SEEK_END);
    long sz = ftell(f);
    fseek(f, 0, SEEK_SET);
    char* buf = (char*)malloc((size_t)sz + 1);
    if (!buf) { fclose(f); return ""; }
    size_t n = fread(buf, 1, (size_t)sz, f);
    buf[n] = '\0';
    fclose(f);
    return buf;
}

bool fs_write(const char* path, const char* content) {
    FILE* f = fopen(path, "wb");
    if (!f) return false;
    size_t len = strlen(content);
    size_t n = fwrite(content, 1, len, f);
    fclose(f);
    return n == len;
}

const char* os_env(const char* name) {
    const char* v = getenv(name);
    return v ? v : "";
}

void os_sleep_ms(int32_t ms) {
    usleep((useconds_t)(ms * 1000));
}

int32_t str_len(const char* s) {
    return s ? (int32_t)strlen(s) : 0;
}

bool str_eq(const char* a, const char* b) {
    if (!a || !b) return false;
    return strcmp(a, b) == 0;
}

bool str_contains(const char* haystack, const char* needle) {
    if (!haystack || !needle) return false;
    return strstr(haystack, needle) != NULL;
}

const char* str_concat(const char* a, const char* b) {
    size_t la = a ? strlen(a) : 0;
    size_t lb = b ? strlen(b) : 0;
    char* out = (char*)malloc(la + lb + 1);
    if (!out) return "";
    if (a) memcpy(out, a, la);
    if (b) memcpy(out + la, b, lb);
    out[la + lb] = '\0';
    return out;
}

const char* http_get(const char* url) {
    CURL* curl = curl_easy_init();
    if (!curl) return "";
    g_last_http_body[0] = '\0';
    struct CurlBuf buf = { g_last_http_body, 0 };
    curl_easy_setopt(curl, CURLOPT_URL, url);
    curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, write_cb);
    curl_easy_setopt(curl, CURLOPT_WRITEDATA, &buf);
    curl_easy_setopt(curl, CURLOPT_FOLLOWLOCATION, 1L);
    curl_easy_perform(curl);
    curl_easy_cleanup(curl);
    return g_last_http_body;
}

const char* http_post_json(const char* url, const char* json, const char* auth_header) {
    CURL* curl = curl_easy_init();
    if (!curl) return "";
    g_last_http_body[0] = '\0';
    struct CurlBuf buf = { g_last_http_body, 0 };
    struct curl_slist* headers = NULL;
    headers = curl_slist_append(headers, "Content-Type: application/json");
    if (auth_header && auth_header[0] != '\0') {
        headers = curl_slist_append(headers, auth_header);
    }
    curl_easy_setopt(curl, CURLOPT_URL, url);
    curl_easy_setopt(curl, CURLOPT_HTTPHEADER, headers);
    curl_easy_setopt(curl, CURLOPT_POSTFIELDS, json);
    curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, write_cb);
    curl_easy_setopt(curl, CURLOPT_WRITEDATA, &buf);
    curl_easy_perform(curl);
    curl_slist_free_all(headers);
    curl_easy_cleanup(curl);
    return g_last_http_body;
}

int32_t http_server_listen(int32_t port) {
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) return -1;
    int opt = 1;
    setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt));
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof(addr));
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = INADDR_ANY;
    addr.sin_port = htons((uint16_t)port);
    if (bind(fd, (struct sockaddr*)&addr, sizeof(addr)) < 0) { close(fd); return -1; }
    if (listen(fd, 16) < 0) { close(fd); return -1; }
    return fd;
}

int32_t http_server_accept(int32_t server_fd) {
    return accept(server_fd, NULL, NULL);
}

const char* http_req_path(int32_t client_fd) {
    char req[4096];
    ssize_t n = recv(client_fd, req, sizeof(req) - 1, 0);
    if (n <= 0) return "/";
    req[n] = '\0';
    g_last_path[0] = '/';
    g_last_path[1] = '\0';
    char method[16];
    if (sscanf(req, "%15s %1023s", method, g_last_path) != 2) {
        strcpy(g_last_path, "/");
    }
    return g_last_path;
}

static void http_send(int32_t fd, int32_t status, const char* ctype, const char* body) {
    char hdr[512];
    size_t blen = strlen(body);
    int hlen = snprintf(hdr, sizeof(hdr),
        "HTTP/1.1 %d OK\r\nContent-Type: %s\r\nContent-Length: %zu\r\nConnection: close\r\n\r\n",
        status, ctype, blen);
    send(fd, hdr, (size_t)hlen, 0);
    send(fd, body, blen, 0);
}

void http_respond_json(int32_t client_fd, int32_t status, const char* json_body) {
    http_send(client_fd, status, "application/json", json_body);
}

void http_respond_html(int32_t client_fd, int32_t status, const char* html_body) {
    http_send(client_fd, status, "text/html; charset=utf-8", html_body);
}

void http_close(int32_t fd) {
    close(fd);
}

bool db_open(const char* path) {
    return sqlite3_open(path, &g_db) == SQLITE_OK;
}

bool db_exec(const char* sql) {
    if (!g_db) return false;
    return sqlite3_exec(g_db, sql, NULL, NULL, NULL) == SQLITE_OK;
}

const char* db_query_text(const char* sql) {
    g_last_sql[0] = '\0';
    if (!g_db) return g_last_sql;
    sqlite3_stmt* stmt = NULL;
    if (sqlite3_prepare_v2(g_db, sql, -1, &stmt, NULL) != SQLITE_OK) return g_last_sql;
    if (sqlite3_step(stmt) == SQLITE_ROW) {
        const unsigned char* txt = sqlite3_column_text(stmt, 0);
        if (txt) {
            strncpy(g_last_sql, (const char*)txt, sizeof(g_last_sql) - 1);
            g_last_sql[sizeof(g_last_sql) - 1] = '\0';
        }
    }
    sqlite3_finalize(stmt);
    return g_last_sql;
}

void db_close(void) {
    if (g_db) { sqlite3_close(g_db); g_db = NULL; }
}

bool discord_send_message(const char* token, const char* channel_id, const char* content) {
    char url[512];
    char auth[512];
    char body[2048];
    snprintf(url, sizeof(url), "https://discord.com/api/v10/channels/%s/messages", channel_id);
    snprintf(auth, sizeof(auth), "Authorization: Bot %s", token);
    snprintf(body, sizeof(body), "{\"content\":\"%s\"}", content);
    const char* resp = http_post_json(url, body, auth);
    return resp && strstr(resp, "\"id\"") != NULL;
}
