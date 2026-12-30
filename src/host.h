#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
typedef struct {
    double now, x, y, left, top, right, bottom, scale;
    uint32_t buttons;
    double scroll;
    uint32_t size, flags, command;
} InkInput;
typedef struct {
    double x, y;
    uint32_t side, sprite;
    uint8_t alpha;
    uint32_t next_ms;
    bool preview;
} InkOutput;
_Static_assert(sizeof(InkInput) == 96 && sizeof(InkOutput) == 40, "Incompatible Rust layout");
void ink_tick(void *pet, const InkInput *input, InkOutput *output);
const uint8_t *ink_image(void *pet, uint32_t sprite, uint32_t side);
enum { Paused = 1, Playful = 2, Inhibited = 4, Dragging = 8, Momentum = 16, Preview = 1, Cancel = 2 };
enum {
    Soft = 1 << 5,
    Snappy = 1 << 6,
    ShortFade = 1 << 7,
    LongFade = 1 << 8,
    Options = 0x7fe0,
    Fast90 = 1 << 15,
    Fast120 = 1 << 16
};
uint32_t ink_action_count(void);
const uint8_t *ink_label(uint32_t index, bool hint, size_t *len);
double ink_duration(uint32_t index);
uint32_t ink_disable(uint32_t index);
uint32_t ink_action(uint32_t index, double elapsed);
uint32_t ink_stride(double distance, bool left);
double ink_rate(uint32_t flags);
void ink_clear(void *pet);
bool ink_playful_only(uint32_t index);
