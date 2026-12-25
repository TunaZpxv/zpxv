#ifndef ZPXV_GFX_H
#define ZPXV_GFX_H

#include <stdint.h>
#include <stdbool.h>

void gfx_init(int32_t win_w, int32_t win_h, const char* title);
void gfx_close(void);
bool gfx_should_close(void);
void gfx_begin(void);
void gfx_end(void);

void gfx_clear(int32_t r, int32_t g, int32_t b);
void gfx_rect(int32_t x, int32_t y, int32_t w, int32_t h, int32_t r, int32_t g, int32_t b, int32_t a);
void gfx_circle(int32_t x, int32_t y, float radius, int32_t r, int32_t g, int32_t b, int32_t a);
void gfx_line(int32_t x1, int32_t y1, int32_t x2, int32_t y2, int32_t r, int32_t g, int32_t b, int32_t a);
void gfx_text(const char* text, int32_t x, int32_t y, int32_t size, int32_t r, int32_t g, int32_t b, int32_t a);
void gfx_text_i64(const char* prefix, int64_t val, int32_t x, int32_t y, int32_t size, int32_t r, int32_t g, int32_t b);

float gfx_dt(void);
double gfx_time(void);
bool gfx_key_down(int32_t key);
bool gfx_key_pressed(int32_t key);
float gfx_mouse_x(void);
float gfx_mouse_y(void);
bool gfx_mouse_down(int32_t button);
float gfx_rand_f32(void);
void gfx_screenshot(const char* path);
bool gfx_auto_screenshot(void);

#endif
