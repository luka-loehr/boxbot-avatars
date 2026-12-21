/*
 * boxbot.h: C interface of the boxbot engine.
 *
 * The engine draws nothing itself. Feed it time and input, then ask for the
 * display list: a flat float buffer of path and paint commands in a 0..1
 * square. Replay it with any 2D API. See ../../docs/boxbot.md for the commands.
 *
 * A bot is not thread-safe: use it from one thread at a time.
 */
#ifndef BOXBOT_H
#define BOXBOT_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct boxbot boxbot_t;

/* display list commands, each followed by its arguments */
enum {
  BOXBOT_BEGIN = 1,   /* start a new path */
  BOXBOT_MOVE = 2,    /* x y */
  BOXBOT_LINE = 3,    /* x y */
  BOXBOT_QUAD = 4,    /* cx cy x y */
  BOXBOT_CUBIC = 5,   /* c1x c1y c2x c2y x y */
  BOXBOT_CLOSE = 6,   /* close the sub-path */
  BOXBOT_FILL = 7,    /* r g b a: fill the current path (it stays current) */
  BOXBOT_STROKE = 8,  /* r g b a width: stroke it, round joins and caps */
  BOXBOT_SAVE = 9,    /* save the clip */
  BOXBOT_RESTORE = 10,/* restore the clip */
  BOXBOT_CLIP = 11    /* intersect the clip with the current path */
};

/* `seed`: FNV-1a of the bot id, so a bot behaves the same everywhere. `state`: index into the state names. */
boxbot_t *boxbot_new(uint32_t seed, uint32_t state);
void boxbot_free(boxbot_t *bot);

/* look. A new bot is Kiste orange (0xf2541b) and a cube. */
void boxbot_set_color(boxbot_t *bot, uint32_t rgb);          /* 0xRRGGBB */
void boxbot_set_shape(boxbot_t *bot, uint32_t shape);
void boxbot_use_identity(boxbot_t *bot, uint32_t seed);      /* the colour and shape that belong to a seed */
void boxbot_set_compact(boxbot_t *bot, uint32_t on);         /* tight framing for small slots */
void boxbot_set_reduced_motion(boxbot_t *bot, uint32_t on); /* on by default: gentle loops, small hops, no fidgeting */
void boxbot_set_blush(boxbot_t *bot, uint32_t on);          /* rosy cheeks, off by default */
void boxbot_set_tongue(boxbot_t *bot, uint32_t on);         /* a tongue, off by default */
void boxbot_set_level_hat(boxbot_t *bot, uint32_t on);      /* on by default: the hat stays level; 0 turns it with the box */
/* style: every part of the look, by index (names and ranges in the catalogue). Choosing a shape loads
   that shape's preset of all of them; values are kept in range. */
void boxbot_set_style(boxbot_t *bot, uint32_t key, float value);
float boxbot_style(boxbot_t *bot, uint32_t key);

/* behaviour */
void boxbot_set_state(boxbot_t *bot, uint32_t state, uint32_t immediate);
uint32_t boxbot_state(boxbot_t *bot);                        /* the state it is in now */
uint32_t boxbot_target(boxbot_t *bot);                       /* the state it is heading for */
void boxbot_play(boxbot_t *bot, uint32_t gesture);

/* input. Positions are relative to the face, in avatar widths. */
void boxbot_set_pointer(boxbot_t *bot, float dx, float dy, uint32_t active);
void boxbot_set_look(boxbot_t *bot, float dx, float dy, uint32_t active);
void boxbot_set_mouth(boxbot_t *bot, float level);           /* 0..1 from audio, every frame while talking */
void boxbot_pet(boxbot_t *bot, float distance);              /* a stroke, in avatar widths */
void boxbot_poke(boxbot_t *bot, float x, float y);           /* a point of the frame, 0..1 */

/* time and output */
void boxbot_step(boxbot_t *bot, float dt);                   /* seconds */
void boxbot_sync(boxbot_t *bot, double server_ms, uint32_t state, double state_since_ms); /* server-clock sync */
const float *boxbot_draw(boxbot_t *bot);                     /* valid until the next call on this bot */
uint32_t boxbot_draw_len(boxbot_t *bot);                     /* number of floats in that list */

/* catalogue: names are NUL-terminated ASCII and live as long as the library */
uint32_t boxbot_state_count(void);
const char *boxbot_state_name(uint32_t index);
uint32_t boxbot_gesture_count(void);
const char *boxbot_gesture_name(uint32_t index);
uint32_t boxbot_shape_count(void);
const char *boxbot_shape_name(uint32_t index);
uint32_t boxbot_style_count(void);
const char *boxbot_style_name(uint32_t index);   /* width, height, corner, hat, hat_round, hat_foot, overhang, shadow, eyes, eye_gap, mouth, line */
float boxbot_style_min(uint32_t index);
float boxbot_style_max(uint32_t index);
uint32_t boxbot_color_count(void);
const char *boxbot_color_name(uint32_t index);
uint32_t boxbot_color_rgb(uint32_t index);

#ifdef __cplusplus
}
#endif

#endif
