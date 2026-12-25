#include "zpxv_gfx.h"
#include "raylib.h"
#include <stdio.h>
#include <stdlib.h>

#define VIRTUAL_W 320
#define VIRTUAL_H 180

static RenderTexture2D g_target;
static int32_t g_win_w = 960;
static int32_t g_win_h = 540;
static bool g_initialized = false;

void gfx_init(int32_t win_w, int32_t win_h, const char* title) {
    g_win_w = win_w;
    g_win_h = win_h;
    SetTraceLogLevel(LOG_WARNING);
    SetConfigFlags(FLAG_WINDOW_RESIZABLE);
    InitWindow(win_w, win_h, title);
    SetTargetFPS(60);
    g_target = LoadRenderTexture(VIRTUAL_W, VIRTUAL_H);
    SetTextureFilter(g_target.texture, TEXTURE_FILTER_POINT);
    g_initialized = true;
}

void gfx_close(void) {
    if (g_initialized) {
        UnloadRenderTexture(g_target);
        CloseWindow();
        g_initialized = false;
    }
}

bool gfx_should_close(void) {
    return WindowShouldClose();
}

void gfx_begin(void) {
    BeginTextureMode(g_target);
}

void gfx_end(void) {
    EndTextureMode();

    int sw = GetScreenWidth();
    int sh = GetScreenHeight();
    float scaleX = (float)sw / (float)VIRTUAL_W;
    float scaleY = (float)sh / (float)VIRTUAL_H;
    float scale = (scaleX < scaleY) ? scaleX : scaleY;

    float drawW = (float)VIRTUAL_W * scale;
    float drawH = (float)VIRTUAL_H * scale;
    float offsetX = ((float)sw - drawW) * 0.5f;
    float offsetY = ((float)sh - drawH) * 0.5f;

    BeginDrawing();
    ClearBackground((Color){ 6, 10, 28, 255 });
    Rectangle src = { 0.0f, 0.0f, (float)VIRTUAL_W, -(float)VIRTUAL_H };
    Rectangle dst = { offsetX, offsetY, drawW, drawH };
    DrawTexturePro(g_target.texture, src, dst, (Vector2){ 0, 0 }, 0.0f, WHITE);
    EndDrawing();
}

void gfx_clear(int32_t r, int32_t g, int32_t b) {
    ClearBackground((Color){ (unsigned char)r, (unsigned char)g, (unsigned char)b, 255 });
}

void gfx_rect(int32_t x, int32_t y, int32_t w, int32_t h, int32_t r, int32_t g, int32_t b, int32_t a) {
    DrawRectangle(x, y, w, h, (Color){ (unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a });
}

void gfx_circle(int32_t x, int32_t y, float radius, int32_t r, int32_t g, int32_t b, int32_t a) {
    DrawCircle(x, y, radius, (Color){ (unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a });
}

void gfx_line(int32_t x1, int32_t y1, int32_t x2, int32_t y2, int32_t r, int32_t g, int32_t b, int32_t a) {
    DrawLine(x1, y1, x2, y2, (Color){ (unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a });
}

void gfx_text(const char* text, int32_t x, int32_t y, int32_t size, int32_t r, int32_t g, int32_t b, int32_t a) {
    DrawText(text, x, y, size, (Color){ (unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a });
}

void gfx_text_i64(const char* prefix, int64_t val, int32_t x, int32_t y, int32_t size, int32_t r, int32_t g, int32_t b) {
    char buf[128];
    snprintf(buf, sizeof(buf), "%s%lld", prefix, (long long)val);
    DrawText(buf, x, y, size, (Color){ (unsigned char)r, (unsigned char)g, (unsigned char)b, 255 });
}

float gfx_dt(void) {
    float dt = GetFrameTime();
    if (dt > 0.05f) dt = 0.05f;
    return dt;
}

double gfx_time(void) {
    return GetTime();
}

bool gfx_key_down(int32_t key) {
    return IsKeyDown(key);
}

bool gfx_key_pressed(int32_t key) {
    return IsKeyPressed(key);
}

float gfx_mouse_x(void) {
    int sw = GetScreenWidth();
    int sh = GetScreenHeight();
    float scaleX = (float)sw / (float)VIRTUAL_W;
    float scaleY = (float)sh / (float)VIRTUAL_H;
    float scale = (scaleX < scaleY) ? scaleX : scaleY;
    float drawW = (float)VIRTUAL_W * scale;
    float offsetX = ((float)sw - drawW) * 0.5f;
    return ((float)GetMouseX() - offsetX) / scale;
}

float gfx_mouse_y(void) {
    int sw = GetScreenWidth();
    int sh = GetScreenHeight();
    float scaleX = (float)sw / (float)VIRTUAL_W;
    float scaleY = (float)sh / (float)VIRTUAL_H;
    float scale = (scaleX < scaleY) ? scaleX : scaleY;
    float drawH = (float)VIRTUAL_H * scale;
    float offsetY = ((float)sh - drawH) * 0.5f;
    return ((float)GetMouseY() - offsetY) / scale;
}

bool gfx_mouse_down(int32_t button) {
    return IsMouseButtonDown(button);
}

float gfx_rand_f32(void) {
    return (float)GetRandomValue(0, 10000) / 10000.0f;
}

void gfx_screenshot(const char* path) {
    Image img = LoadImageFromTexture(g_target.texture);
    ImageFlipVertical(&img);
    ImageResizeNN(&img, VIRTUAL_W * 3, VIRTUAL_H * 3);
    ExportImage(img, path);
    UnloadImage(img);
}

bool gfx_auto_screenshot(void) {
    const char* path = getenv("ZPXV_SCREENSHOT");
    if (path != NULL && path[0] != '\0') {
        gfx_screenshot(path);
        return true;
    }
    return false;
}
