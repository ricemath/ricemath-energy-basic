/* C99 check of the _propagate exports: values, gradient, errors, atomic outputs. */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_energybasic.h"
#include "ricemath_energybasic_uncertain.h"

static int failures;
#define CHECK(c) do { if (!(c)) { printf("fail line %d: %s\n", __LINE__, #c); failures++; } } while (0)

int main(void) {
    const double v[3] = {21.0, 600.0, 200.0}, u[3] = {0.5, 30.0, 5.0};
    double plain = 0.0, out = 0.0, sd = 0.0, grad[3] = {0.0, 0.0, 0.0};
    int32_t note = -1;
    CHECK(rm_energybasic_balance_point(v[0], v[1], v[2], &plain, NULL) == 0);
    CHECK(rm_energybasic_balance_point_propagate(v, u, NULL, &out, &sd, &note, grad, NULL) == 0);
    CHECK(memcmp(&plain, &out, sizeof out) == 0);
    CHECK(note == 0 && sd > 0.0);
    {
        double var = 0.0, sd2 = 0.0, o2 = 0.0;
        int32_t n2 = -1;
        const double r[9] = {1, 0.3, -0.2, 0.3, 1, 0.5, -0.2, 0.5, 1};
        int i, j;
        CHECK(rm_energybasic_balance_point_propagate(v, u, r, &o2, &sd2, &n2, grad, NULL) == 0);
        for (i = 0; i < 3; i++) for (j = 0; j < 3; j++) var += grad[i] * grad[j] * u[i] * u[j] * r[i * 3 + j];
        CHECK(fabs(sd2 - sqrt(var)) <= 1e-9 * sqrt(var));
        CHECK(rm_energybasic_balance_point_propagate(v, u, NULL, &o2, &sd2, &n2, NULL, NULL) == 0);
    }
    {
        const float vf[3] = {21.0f, 600.0f, 200.0f}, uf[3] = {0.5f, 30.0f, 5.0f};
        float of = 0.0f, sf = 0.0f, gf[3];
        int32_t nf = 0;
        CHECK(rm_energybasic_balance_point_propagate_f32(vf, uf, NULL, &of, &sf, &nf, gf, NULL) == 0);
        CHECK(sf > 0.0f);
    }
    {
        const double sv[7] = {100.0, 200.0, 0.5, 80.0, 100.0, 10.0, 3.45}, su[7] = {1, 1, 0.01, 1, 1, 1, 0.1};
        double so[3], ss[3], sg[21];
        int32_t sn[3];
        CHECK(rm_energybasic_iso13790_gain_split_propagate(sv, su, NULL, so, ss, sn, sg, NULL) == 0);
        CHECK(ss[0] > 0.0 && ss[1] > 0.0 && ss[2] > 0.0);
    }
    {
        const double bad[3] = {-1.0, 0.0, 0.0};
        double o3 = 1.0, s3 = 2.0, g3[3] = {4.0, 4.0, 4.0};
        int32_t n3 = 3;
        rm_energybasic_error_detail d;
        CHECK(rm_energybasic_balance_point_propagate(v, bad, NULL, &o3, &s3, &n3, g3, &d) == 513);
        CHECK(strcmp(d.field, "std_dev") == 0);
        CHECK(o3 == 1.0 && s3 == 2.0 && n3 == 3 && g3[0] == 4.0 && g3[2] == 4.0);
        CHECK(rm_energybasic_balance_point_propagate(v, NULL, NULL, &o3, &s3, &n3, g3, &d) == 3 + 256 * 2);
        CHECK(o3 == 1.0 && s3 == 2.0 && n3 == 3);
    }
    if (failures == 0) printf("propagate ok\n");
    return failures != 0;
}
