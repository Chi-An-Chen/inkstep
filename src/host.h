#pragma once
#include <stdbool.h>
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
