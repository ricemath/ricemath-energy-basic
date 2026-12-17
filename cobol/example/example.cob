      * Heating degree days of one day: min 2, max 10, base 15.5.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMEBCONS.
       01 T-MIN COMP-2 VALUE 2.
       01 T-MAX COMP-2 VALUE 10.
       01 T-BASE COMP-2 VALUE 15.5.
       01 DEGREE-DAYS COMP-2 VALUE 0.
       01 STATUS-CODE PIC S9(9) COMP-5.
       01 KIND-CODE PIC S9(9) COMP-5.
       01 NO-DETAIL USAGE POINTER VALUE NULL.
       01 SHOWN PIC -9(4).9(4).
       PROCEDURE DIVISION.
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE T-MIN T-MAX T-BASE
               BY REFERENCE DEGREE-DAYS
               BY VALUE NO-DETAIL
               RETURNING STATUS-CODE
           IF STATUS-CODE = RM-OK
               MOVE DEGREE-DAYS TO SHOWN
               DISPLAY "degree days: " SHOWN
           ELSE
               DISPLAY "error status: " STATUS-CODE
           END-IF
      * A bad day: the highest value is below the lowest.
           MOVE 12 TO T-MIN
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE T-MIN T-MAX T-BASE
               BY REFERENCE DEGREE-DAYS
               BY VALUE NO-DETAIL
               RETURNING STATUS-CODE
           CALL STATIC "rm_energybasic_error_kind" USING
               BY VALUE STATUS-CODE RETURNING KIND-CODE
           IF KIND-CODE = RM-INVALID-INPUT
               DISPLAY "invalid input, status " STATUS-CODE
           END-IF
           STOP RUN.
