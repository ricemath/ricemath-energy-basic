      * Structs of capi/include/ricemath_energybasic.h, in C field order.
      * double is COMP-2, float is COMP-1, int32_t is PIC S9(9) COMP-5,
      * uint32_t is PIC 9(9) COMP-5, uint64_t is PIC 9(18) COMP-5.
      * Use a group below as the BY REFERENCE argument of a CALL.
       01 RM-ERROR-DETAIL.
          05 RM-DETAIL-CODE      PIC S9(9) COMP-5.
          05 RM-DETAIL-SET       PIC 9(9) COMP-5.
          05 RM-DETAIL-EXPECTED-N PIC 9(18) COMP-5.
          05 RM-DETAIL-FOUND-N   PIC 9(18) COMP-5.
          05 RM-DETAIL-INDEX-N   PIC 9(18) COMP-5.
          05 RM-DETAIL-EXPECTED-V COMP-2.
          05 RM-DETAIL-FOUND-V   COMP-2.
          05 RM-DETAIL-FIELD     PIC X(32).
          05 RM-DETAIL-REASON    PIC X(128).
       01 RM-TWO-NODE.
          05 RM-TN-C-AIR         COMP-2.
          05 RM-TN-C-MASS        COMP-2.
          05 RM-TN-G-AIR-OUT     COMP-2.
          05 RM-TN-G-AIR-MASS    COMP-2.
          05 RM-TN-G-MASS-OUT    COMP-2.
       01 RM-TWO-NODE-F32.
          05 RM-TNF-C-AIR        COMP-1.
          05 RM-TNF-C-MASS       COMP-1.
          05 RM-TNF-G-AIR-OUT    COMP-1.
          05 RM-TNF-G-AIR-MASS   COMP-1.
          05 RM-TNF-G-MASS-OUT   COMP-1.
       01 RM-FIT-RESULT.
          05 RM-FIT-C            COMP-2.
          05 RM-FIT-N            COMP-2.
          05 RM-FIT-R-SQUARED    COMP-2.
       01 RM-FIT-RESULT-F32.
          05 RM-FITF-C           COMP-1.
          05 RM-FITF-N           COMP-1.
          05 RM-FITF-R-SQUARED   COMP-1.
       01 RM-FIVE-R-ONE-C.
          05 RM-5R-H-VE          COMP-2.
          05 RM-5R-H-IS          COMP-2.
          05 RM-5R-H-W           COMP-2.
          05 RM-5R-H-MS          COMP-2.
          05 RM-5R-H-EM          COMP-2.
          05 RM-5R-C-M           COMP-2.
       01 RM-FIVE-R-ONE-C-F32.
          05 RM-5RF-H-VE         COMP-1.
          05 RM-5RF-H-IS         COMP-1.
          05 RM-5RF-H-W          COMP-1.
          05 RM-5RF-H-MS         COMP-1.
          05 RM-5RF-H-EM         COMP-1.
          05 RM-5RF-C-M          COMP-1.
       01 RM-FIVE-R-ONE-C-INPUT.
          05 RM-5RI-T-SUP        COMP-2.
          05 RM-5RI-T-EXT        COMP-2.
          05 RM-5RI-PHI-AIR      COMP-2.
          05 RM-5RI-PHI-SURFACE  COMP-2.
          05 RM-5RI-PHI-MASS     COMP-2.
       01 RM-FIVE-R-ONE-C-INPUT-F32.
          05 RM-5RIF-T-SUP       COMP-1.
          05 RM-5RIF-T-EXT       COMP-1.
          05 RM-5RIF-PHI-AIR     COMP-1.
          05 RM-5RIF-PHI-SURFACE COMP-1.
          05 RM-5RIF-PHI-MASS    COMP-1.
       01 RM-FIVE-R-ONE-C-STATE.
          05 RM-5RS-MASS-END     COMP-2.
          05 RM-5RS-MASS-MEAN    COMP-2.
          05 RM-5RS-SURFACE      COMP-2.
          05 RM-5RS-AIR          COMP-2.
       01 RM-FIVE-R-ONE-C-STATE-F32.
          05 RM-5RSF-MASS-END    COMP-1.
          05 RM-5RSF-MASS-MEAN   COMP-1.
          05 RM-5RSF-SURFACE     COMP-1.
          05 RM-5RSF-AIR         COMP-1.
       01 RM-HEATING-YEAR.
          05 RM-HY-BASE          COMP-2.
          05 RM-HY-DD            COMP-2 OCCURS 12.
          05 RM-HY-DD-YEAR       COMP-2.
          05 RM-HY-ENERGY-MONTH  COMP-2 OCCURS 12.
          05 RM-HY-ENERGY-YEAR   COMP-2.
          05 RM-HY-HEAT-YEAR     COMP-2.
          05 RM-HY-MEAN-POWER    COMP-2.
       01 RM-HEATING-DEGREE-DAYS.
          05 RM-HD-HEAT          COMP-2.
          05 RM-HD-ENERGY        COMP-2.
