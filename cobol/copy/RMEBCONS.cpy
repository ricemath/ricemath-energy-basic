      * Status codes, kinds, methods and detail flags of
      * capi/include/ricemath_energybasic.h.
      * Status 0 is success. Otherwise status = kind + 256 * (position + 1),
      * or the kind alone. Call rm_energybasic_error_kind to get the kind.
       78 RM-OK                 VALUE 0.
       78 RM-INVALID-INPUT      VALUE 1.
       78 RM-NO-VALUE           VALUE 2.
       78 RM-NULL-POINTER       VALUE 3.
       78 RM-PANIC              VALUE 4.
       78 RM-UNKNOWN-ERROR      VALUE 5.
       78 RM-DETAIL-EXPECTED    VALUE 1.
       78 RM-DETAIL-FOUND       VALUE 2.
       78 RM-DETAIL-INDEX       VALUE 4.
       78 RM-DETAIL-EXPECTED-VALUE VALUE 8.
       78 RM-DETAIL-FOUND-VALUE VALUE 16.
       78 RM-KIND-HEATING       VALUE 0.
       78 RM-KIND-COOLING       VALUE 1.
       78 RM-METHOD-MEAN        VALUE 0.
       78 RM-METHOD-MET-OFFICE  VALUE 1.
       78 RM-METHOD-SINGLE-SINE VALUE 2.
