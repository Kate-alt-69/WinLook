#include "wl_Lanimate.h"

#include <math.h>
#include <stddef.h>
#include <string.h>

typedef struct wl_Lanimate_svg_cursor {
    const char *data;
    unsigned int len;
    unsigned int pos;
} wl_Lanimate_svg_cursor;

static int wl_Lanimate_svg_is_sep(char ch)
{
    return ch == ' ' || ch == '\t' || ch == '\r' || ch == '\n' || ch == ',';
}

static int wl_Lanimate_svg_is_digit(char ch)
{
    return ch >= '0' && ch <= '9';
}

static int wl_Lanimate_svg_is_command(char ch)
{
    switch (ch) {
    case 'M': case 'm':
    case 'L': case 'l':
    case 'H': case 'h':
    case 'V': case 'v':
    case 'C': case 'c':
    case 'S': case 's':
    case 'Q': case 'q':
    case 'T': case 't':
    case 'A': case 'a':
    case 'Z': case 'z':
        return 1;
    default:
        return 0;
    }
}

static void wl_Lanimate_svg_skip_ws_comma(wl_Lanimate_svg_cursor *cursor)
{
    while (cursor->pos < cursor->len && wl_Lanimate_svg_is_sep(cursor->data[cursor->pos])) {
        cursor->pos++;
    }
}

static int wl_Lanimate_svg_read_number(wl_Lanimate_svg_cursor *cursor, double *out_value)
{
    unsigned int start;
    double sign;
    double int_part;
    double frac_part;
    double frac_div;
    int has_digits;
    int exp_sign;
    int exp_val;
    int has_exp_digits;
    unsigned int exp_pos;

    wl_Lanimate_svg_skip_ws_comma(cursor);
    if (cursor->pos >= cursor->len) return 0;

    start = cursor->pos;
    sign = 1.0;
    if (cursor->data[cursor->pos] == '+') {
        cursor->pos++;
    } else if (cursor->data[cursor->pos] == '-') {
        sign = -1.0;
        cursor->pos++;
    }

    int_part = 0.0;
    frac_part = 0.0;
    frac_div = 1.0;
    has_digits = 0;

    while (cursor->pos < cursor->len && wl_Lanimate_svg_is_digit(cursor->data[cursor->pos])) {
        has_digits = 1;
        int_part = int_part * 10.0 + (double)(cursor->data[cursor->pos] - '0');
        cursor->pos++;
    }

    if (cursor->pos < cursor->len && cursor->data[cursor->pos] == '.') {
        cursor->pos++;
        while (cursor->pos < cursor->len && wl_Lanimate_svg_is_digit(cursor->data[cursor->pos])) {
            has_digits = 1;
            frac_div *= 10.0;
            frac_part += (double)(cursor->data[cursor->pos] - '0') / frac_div;
            cursor->pos++;
        }
    }

    if (!has_digits) {
        cursor->pos = start;
        return 0;
    }

    *out_value = sign * (int_part + frac_part);

    if (cursor->pos < cursor->len &&
        (cursor->data[cursor->pos] == 'e' || cursor->data[cursor->pos] == 'E')) {
        exp_pos = cursor->pos;
        cursor->pos++;
        exp_sign = 1;
        if (cursor->pos < cursor->len && cursor->data[cursor->pos] == '+') {
            cursor->pos++;
        } else if (cursor->pos < cursor->len && cursor->data[cursor->pos] == '-') {
            exp_sign = -1;
            cursor->pos++;
        }
        exp_val = 0;
        has_exp_digits = 0;
        while (cursor->pos < cursor->len && wl_Lanimate_svg_is_digit(cursor->data[cursor->pos])) {
            has_exp_digits = 1;
            if (exp_val < 1000) {
                exp_val = exp_val * 10 + (cursor->data[cursor->pos] - '0');
            }
            cursor->pos++;
        }
        if (!has_exp_digits) {
            cursor->pos = exp_pos;
            return 0;
        }
        *out_value *= pow(10.0, (double)(exp_sign * exp_val));
    }

    if (*out_value != *out_value) return 0;
    return 1;
}

static int wl_Lanimate_svg_read_flag(wl_Lanimate_svg_cursor *cursor, unsigned int *out_flag)
{
    char ch;

    wl_Lanimate_svg_skip_ws_comma(cursor);
    if (cursor->pos >= cursor->len) return 0;
    ch = cursor->data[cursor->pos];
    if (ch != '0' && ch != '1') return 0;
    cursor->pos++;
    *out_flag = (ch == '1') ? 1U : 0U;
    return 1;
}

static int wl_Lanimate_svg_has_more_args(wl_Lanimate_svg_cursor *cursor)
{
    unsigned int saved;
    char ch;

    saved = cursor->pos;
    wl_Lanimate_svg_skip_ws_comma(cursor);
    if (cursor->pos >= cursor->len) {
        cursor->pos = saved;
        return 0;
    }
    ch = cursor->data[cursor->pos];
    cursor->pos = saved;
    return !wl_Lanimate_svg_is_command(ch);
}

static wl_Lanimate_result wl_Lanimate_svg_push_cmd(
    wl_Lanimate_path_command *out_commands,
    unsigned int max_commands,
    unsigned int *count,
    const wl_Lanimate_path_command *cmd
)
{
    if (*count >= max_commands || *count >= WL_LANIMATE_MAX_SVG_COMMANDS) {
        return WL_LANIMATE_INVALID_ARGUMENT;
    }
    out_commands[*count] = *cmd;
    (*count)++;
    return WL_LANIMATE_OK;
}

wl_Lanimate_result wl_Lanimate_svg_parse_path(
    const char *path_data,
    unsigned int path_len,
    wl_Lanimate_path_command *out_commands,
    unsigned int max_commands,
    unsigned int *out_count
)
{
    wl_Lanimate_svg_cursor cursor;
    wl_Lanimate_point2 current;
    wl_Lanimate_point2 subpath_start;
    wl_Lanimate_point2 last_cubic_ctrl;
    wl_Lanimate_point2 last_quad_ctrl;
    int has_cubic_ctrl;
    int has_quad_ctrl;
    unsigned int count;
    char active_cmd;
    int first_pair;
    wl_Lanimate_path_command cmd;
    double x;
    double y;
    double x1;
    double y1;
    double x2;
    double y2;
    double rx;
    double ry;
    double rot;
    unsigned int large_arc;
    unsigned int sweep;
    int rel;

    if (out_count != NULL) *out_count = 0U;
    if (path_data == NULL || out_commands == NULL || out_count == NULL) {
        return WL_LANIMATE_INVALID_ARGUMENT;
    }
    if (path_len == 0U || path_len > WL_LANIMATE_MAX_SVG_INPUT_BYTES) {
        return WL_LANIMATE_INVALID_ARGUMENT;
    }

    cursor.data = path_data;
    cursor.len = path_len;
    cursor.pos = 0U;
    current.x = 0.0;
    current.y = 0.0;
    subpath_start = current;
    last_cubic_ctrl = current;
    last_quad_ctrl = current;
    has_cubic_ctrl = 0;
    has_quad_ctrl = 0;
    count = 0U;
    active_cmd = 0;

    while (1) {
        wl_Lanimate_svg_skip_ws_comma(&cursor);
        if (cursor.pos >= cursor.len) break;

        if (!wl_Lanimate_svg_is_command(cursor.data[cursor.pos])) {
            return WL_LANIMATE_INVALID_ARGUMENT;
        }
        active_cmd = cursor.data[cursor.pos];
        cursor.pos++;

        if (active_cmd == 'Z' || active_cmd == 'z') {
            memset(&cmd, 0, sizeof(cmd));
            cmd.kind = WL_LANIMATE_PATH_CLOSE;
            if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                return WL_LANIMATE_INVALID_ARGUMENT;
            }
            current = subpath_start;
            has_cubic_ctrl = 0;
            has_quad_ctrl = 0;
            continue;
        }

        first_pair = 1;
        do {
            rel = (active_cmd >= 'a' && active_cmd <= 'z');
            memset(&cmd, 0, sizeof(cmd));

            switch (active_cmd) {
            case 'M':
            case 'm':
                if (!wl_Lanimate_svg_read_number(&cursor, &x) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y)) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                if (rel) {
                    x += current.x;
                    y += current.y;
                }
                cmd.kind = first_pair ? WL_LANIMATE_PATH_MOVE_TO : WL_LANIMATE_PATH_LINE_TO;
                cmd.p1.x = x;
                cmd.p1.y = y;
                if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                current.x = x;
                current.y = y;
                if (first_pair) {
                    subpath_start = current;
                    first_pair = 0;
                }
                has_cubic_ctrl = 0;
                has_quad_ctrl = 0;
                break;

            case 'L':
            case 'l':
                if (!wl_Lanimate_svg_read_number(&cursor, &x) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y)) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                if (rel) {
                    x += current.x;
                    y += current.y;
                }
                cmd.kind = WL_LANIMATE_PATH_LINE_TO;
                cmd.p1.x = x;
                cmd.p1.y = y;
                if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                current.x = x;
                current.y = y;
                has_cubic_ctrl = 0;
                has_quad_ctrl = 0;
                break;

            case 'H':
            case 'h':
                if (!wl_Lanimate_svg_read_number(&cursor, &x)) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                if (rel) x += current.x;
                cmd.kind = WL_LANIMATE_PATH_LINE_TO;
                cmd.p1.x = x;
                cmd.p1.y = current.y;
                if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                current.x = x;
                has_cubic_ctrl = 0;
                has_quad_ctrl = 0;
                break;

            case 'V':
            case 'v':
                if (!wl_Lanimate_svg_read_number(&cursor, &y)) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                if (rel) y += current.y;
                cmd.kind = WL_LANIMATE_PATH_LINE_TO;
                cmd.p1.x = current.x;
                cmd.p1.y = y;
                if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                current.y = y;
                has_cubic_ctrl = 0;
                has_quad_ctrl = 0;
                break;

            case 'C':
            case 'c':
                if (!wl_Lanimate_svg_read_number(&cursor, &x1) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y1) ||
                    !wl_Lanimate_svg_read_number(&cursor, &x2) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y2) ||
                    !wl_Lanimate_svg_read_number(&cursor, &x) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y)) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                if (rel) {
                    x1 += current.x; y1 += current.y;
                    x2 += current.x; y2 += current.y;
                    x += current.x; y += current.y;
                }
                cmd.kind = WL_LANIMATE_PATH_CUBIC_TO;
                cmd.p1.x = x1; cmd.p1.y = y1;
                cmd.p2.x = x2; cmd.p2.y = y2;
                cmd.p3.x = x; cmd.p3.y = y;
                if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                last_cubic_ctrl = cmd.p2;
                has_cubic_ctrl = 1;
                has_quad_ctrl = 0;
                current = cmd.p3;
                break;

            case 'S':
            case 's':
                if (!wl_Lanimate_svg_read_number(&cursor, &x2) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y2) ||
                    !wl_Lanimate_svg_read_number(&cursor, &x) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y)) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                if (has_cubic_ctrl) {
                    x1 = 2.0 * current.x - last_cubic_ctrl.x;
                    y1 = 2.0 * current.y - last_cubic_ctrl.y;
                } else {
                    x1 = current.x;
                    y1 = current.y;
                }
                if (rel) {
                    x2 += current.x; y2 += current.y;
                    x += current.x; y += current.y;
                }
                cmd.kind = WL_LANIMATE_PATH_CUBIC_TO;
                cmd.p1.x = x1; cmd.p1.y = y1;
                cmd.p2.x = x2; cmd.p2.y = y2;
                cmd.p3.x = x; cmd.p3.y = y;
                if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                last_cubic_ctrl = cmd.p2;
                has_cubic_ctrl = 1;
                has_quad_ctrl = 0;
                current = cmd.p3;
                break;

            case 'Q':
            case 'q':
                if (!wl_Lanimate_svg_read_number(&cursor, &x1) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y1) ||
                    !wl_Lanimate_svg_read_number(&cursor, &x) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y)) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                if (rel) {
                    x1 += current.x; y1 += current.y;
                    x += current.x; y += current.y;
                }
                cmd.kind = WL_LANIMATE_PATH_QUAD_TO;
                cmd.p1.x = x1; cmd.p1.y = y1;
                cmd.p2.x = x; cmd.p2.y = y;
                if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                last_quad_ctrl = cmd.p1;
                has_quad_ctrl = 1;
                has_cubic_ctrl = 0;
                current = cmd.p2;
                break;

            case 'T':
            case 't':
                if (!wl_Lanimate_svg_read_number(&cursor, &x) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y)) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                if (has_quad_ctrl) {
                    x1 = 2.0 * current.x - last_quad_ctrl.x;
                    y1 = 2.0 * current.y - last_quad_ctrl.y;
                } else {
                    x1 = current.x;
                    y1 = current.y;
                }
                if (rel) {
                    x += current.x;
                    y += current.y;
                }
                cmd.kind = WL_LANIMATE_PATH_QUAD_TO;
                cmd.p1.x = x1; cmd.p1.y = y1;
                cmd.p2.x = x; cmd.p2.y = y;
                if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                last_quad_ctrl = cmd.p1;
                has_quad_ctrl = 1;
                has_cubic_ctrl = 0;
                current = cmd.p2;
                break;

            case 'A':
            case 'a':
                if (!wl_Lanimate_svg_read_number(&cursor, &rx) ||
                    !wl_Lanimate_svg_read_number(&cursor, &ry) ||
                    !wl_Lanimate_svg_read_number(&cursor, &rot) ||
                    !wl_Lanimate_svg_read_flag(&cursor, &large_arc) ||
                    !wl_Lanimate_svg_read_flag(&cursor, &sweep) ||
                    !wl_Lanimate_svg_read_number(&cursor, &x) ||
                    !wl_Lanimate_svg_read_number(&cursor, &y)) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                if (rel) {
                    x += current.x;
                    y += current.y;
                }
                cmd.kind = WL_LANIMATE_PATH_ARC_TO;
                cmd.rx = fabs(rx);
                cmd.ry = fabs(ry);
                cmd.x_axis_rotation_deg = rot;
                cmd.large_arc = large_arc;
                cmd.sweep = sweep;
                cmd.p1.x = x;
                cmd.p1.y = y;
                if (wl_Lanimate_svg_push_cmd(out_commands, max_commands, &count, &cmd) != WL_LANIMATE_OK) {
                    return WL_LANIMATE_INVALID_ARGUMENT;
                }
                current = cmd.p1;
                has_cubic_ctrl = 0;
                has_quad_ctrl = 0;
                break;

            default:
                return WL_LANIMATE_INVALID_ARGUMENT;
            }
        } while (wl_Lanimate_svg_has_more_args(&cursor));
    }

    if (count == 0U) return WL_LANIMATE_INVALID_ARGUMENT;
    *out_count = count;
    return WL_LANIMATE_OK;
}
