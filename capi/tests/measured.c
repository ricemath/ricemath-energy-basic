/* C99 check of the measured _u and _f32_u exports: bits, notes, errors, four threads. */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_energybasic.h"
#include "ricemath_energybasic_uncertain.h"

static int failures;
#define CHECK(c)                                        \
    do {                                                \
        if (!(c)) {                                     \
            printf("fail line %d: %s\n", __LINE__, #c); \
            failures++;                                 \
        }                                               \
    } while (0)

static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static void check_values(void) {
    const rm_measured t = {21.0, 0.5};
    const rm_measured g = {600.0, 30.0};
    const rm_measured u = {200.0, 5.0};
    const double v[3] = {21.0, 600.0, 200.0};
    const double s[3] = {0.5, 30.0, 5.0};
    double plain = 0.0;
    double po = 0.0;
    double ps = 0.0;
    int32_t pn = -1;
    rm_measured_out m = {0.0, 0.0, -1};
    CHECK(rm_energybasic_balance_point(v[0], v[1], v[2], &plain, NULL) == 0);
    CHECK(rm_energybasic_balance_point_propagate(v, s, NULL, &po, &ps, &pn, NULL, NULL) == 0);
    CHECK(rm_energybasic_balance_point_u(t, g, u, &m, NULL) == 0);
    CHECK(same_bits(m.value, plain) && same_bits(m.value, po));
    CHECK(same_bits(m.std_dev, ps) && m.note == pn);
}

static void check_f32(void) {
    const rm_measured_f32 t = {21.0f, 0.5f};
    const rm_measured_f32 g = {600.0f, 30.0f};
    const rm_measured_f32 u = {200.0f, 5.0f};
    const rm_measured_f32 ex = {200.0f, 0.0f};
    float plain = 0.0f;
    rm_measured_out_f32 m = {0.0f, 0.0f, -1};
    CHECK(rm_energybasic_balance_point_f32(21.0f, 600.0f, 200.0f, &plain, NULL) == 0);
    CHECK(rm_energybasic_balance_point_f32_u(t, g, u, &m, NULL) == 0);
    CHECK(m.value == plain && m.std_dev > 0.0f);
    CHECK(rm_energybasic_balance_point_f32_u((rm_measured_f32){21.0f, 0.0f},
                                             (rm_measured_f32){600.0f, 0.0f}, ex, &m, NULL) == 0);
    CHECK(m.std_dev == 0.0f && m.note == 0);
}

static void check_split_and_note(void) {
    rm_measured_out o[3];
    rm_measured_out one = {0.0, 0.0, -1};
    const rm_measured a = {100.0, 1.0};
    const rm_measured b = {200.0, 1.0};
    const rm_measured c = {0.5, 0.01};
    const rm_measured d = {80.0, 1.0};
    const rm_measured e = {100.0, 1.0};
    const rm_measured f = {10.0, 1.0};
    const rm_measured h = {3.45, 0.1};
    CHECK(rm_energybasic_iso13790_gain_split_u(a, b, c, d, e, f, h, o, NULL) == 0);
    CHECK(o[0].std_dev > 0.0 && o[1].std_dev > 0.0 && o[2].std_dev > 0.0);
    /* mean 7.0 is 0.2 below base 7.2, inside 2 standard deviations: near_limit */
    CHECK(rm_energybasic_hdd_mean_u((rm_measured){2.0, 0.1}, (rm_measured){12.0, 0.1},
                                    (rm_measured){7.0, 0.5}, &one, NULL) == 0);
    CHECK((one.note & 255) == RM_ENERGYBASIC_NOTE_NEAR_LIMIT && (one.note >> 8) >= 1);
    CHECK(strncmp(rm_energybasic_note_text(one.note), "near_limit", 10) == 0);
}

static void check_errors(void) {
    const rm_measured t = {21.0, 0.5};
    const rm_measured g = {600.0, 30.0};
    const rm_measured bad = {200.0, -1.0};
    const rm_measured nan = {200.0, NAN};
    rm_measured_out m = {1.0, 2.0, 3};
    rm_energybasic_error_detail d;
    CHECK(rm_energybasic_balance_point_u(t, g, bad, &m, &d) == 513);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(same_bits(m.value, 1.0) && same_bits(m.std_dev, 2.0) && m.note == 3);
    CHECK(rm_energybasic_balance_point_u(t, g, nan, &m, &d) == 513);
    CHECK(rm_energybasic_balance_point_u(t, g, (rm_measured){-5.0, 0.0}, &m, &d) != 0);
    CHECK(same_bits(m.value, 1.0) && m.note == 3);
    CHECK(rm_energybasic_balance_point_u(t, g, g, NULL, &d) == 3 + 256 * 4);
    CHECK(strcmp(d.field, "out") == 0);
}

static void *worker(void *arg) {
    int i;
    int *bad = (int *)arg;
    const rm_measured t = {21.0, 0.5};
    const rm_measured g = {600.0, 30.0};
    const rm_measured u = {200.0, 5.0};
    rm_measured_out first;
    rm_measured_out m;
    rm_energybasic_error_detail d;
    if (rm_energybasic_balance_point_u(t, g, u, &first, NULL) != 0) {
        *bad = 1;
    }
    for (i = 0; i < 2000; i++) {
        if (rm_energybasic_balance_point_u(t, g, u, &m, NULL) != 0 || !same_bits(m.value, first.value) ||
            !same_bits(m.std_dev, first.std_dev) || m.note != first.note) {
            *bad = 1;
        }
        if (rm_energybasic_balance_point_u(t, g, (rm_measured){1.0, -1.0}, &m, &d) != 513 ||
            strcmp(d.field, "std_dev") != 0) {
            *bad = 1;
        }
    }
    return NULL;
}

static void check_threads(void) {
    pthread_t th[4];
    int bad[4] = {0, 0, 0, 0};
    int i;
    for (i = 0; i < 4; i++) {
        CHECK(pthread_create(&th[i], NULL, worker, &bad[i]) == 0);
    }
    for (i = 0; i < 4; i++) {
        pthread_join(th[i], NULL);
        CHECK(bad[i] == 0);
    }
}

int main(void) {
    check_values();
    check_f32();
    check_split_and_note();
    check_errors();
    check_threads();
    if (failures == 0) {
        printf("measured ok\n");
    }
    return failures != 0;
}
