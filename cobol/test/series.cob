      * Replays the series reference files of tests/data/ against the C
      * library: bins.tsv, tracer_gas.tsv (series rows) and variable_base.tsv.
      * Usage: series <file>. Exit code 1 when a row fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SERIES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIX ASSIGN TO DYNAMIC FIX-NAME
               ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS FIX-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD FIX.
       01 FIX-REC PIC X(8000).
       WORKING-STORAGE SECTION.
       COPY RMEBCONS.
       01 FIX-NAME PIC X(256).
       01 FIX-STATUS PIC XX.
       01 EOF-FLAG PIC 9 VALUE 0.
       01 TAB-CH PIC X VALUE X"09".
       01 NULL-PTR USAGE POINTER VALUE NULL.
       01 F-TAB.
          05 F PIC X(8000) OCCURS 10.
       01 FN-NAME PIC X(40).
       01 KIND-TEXT PIC X(40).
       01 C-ERR PIC X(80).
       01 SRC PIC X(8000).
       01 PART-A PIC X(8000).
       01 PART-B PIC X(8000).
       01 PART-C PIC X(8000).
       01 W-TOK PIC X(100).
       01 W-PTR PIC 9(9) COMP-5.
       01 P-ROW PIC 9(9) COMP-5.
       01 W-BITS PIC S9(18) COMP-5.
       01 W-FLOAT REDEFINES W-BITS COMP-2.
       01 PARSED.
          05 P-ROWS OCCURS 6.
             10 P-N PIC 9(18) COMP-5.
             10 P-VAL COMP-2 OCCURS 1000.
       01 OUT-TAB.
          05 R-VAL COMP-2 OCCURS 8.
       01 ST PIC S9(9) COMP-5.
       01 KIND-RES PIC S9(9) COMP-5.
       01 KIND-ARG PIC S9(9) COMP-5.
       01 STEPS PIC 9(18) COMP-5.
       01 EPS COMP-2.
       01 TOL COMP-2.
       01 DIFF COMP-2.
       01 E-K COMP-2.
       01 E-O COMP-2.
       01 E-S COMP-2.
       01 IX PIC 9(9) COMP-5.
       01 KNOWN PIC 9.
       01 ROWS PIC 9(9) VALUE 0.
       01 ERR-ROWS PIC 9(9) VALUE 0.
       01 FAILED PIC 9(9) VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           COMPUTE EPS = 2 ** -52
           ACCEPT FIX-NAME FROM ARGUMENT-VALUE
           OPEN INPUT FIX
           IF FIX-STATUS NOT = "00"
               DISPLAY "cannot open " FIX-NAME
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL EOF-FLAG = 1
               READ FIX
                   AT END MOVE 1 TO EOF-FLAG
                   NOT AT END PERFORM ROW
               END-READ
           END-PERFORM
           CLOSE FIX
           DISPLAY "rows replayed: " ROWS " error rows: " ERR-ROWS
               " failed: " FAILED
           IF ROWS = 0 OR FAILED > 0
               DISPLAY "COBOL SERIES TESTS FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "COBOL SERIES TESTS PASSED"
           END-IF
           STOP RUN.

       ROW.
           IF FIX-REC(1:1) = "#" OR FIX-REC = SPACES
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F-TAB
           UNSTRING FIX-REC DELIMITED BY TAB-CH INTO
               F(1) F(2) F(3) F(4) F(5) F(6) F(7) F(8) F(9) F(10)
           END-UNSTRING
           MOVE F(1) TO FN-NAME
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 6
               MOVE 0 TO P-N(IX)
           END-PERFORM
           MOVE 0 TO KNOWN
           MOVE 0 TO KIND-ARG
           EVALUATE FN-NAME
           WHEN "temperature_bins"
           WHEN "degree_days_from_bins"
           WHEN "bin_energy"
               MOVE F(2) TO KIND-TEXT
               MOVE F(6) TO C-ERR
               MOVE F(3) TO SRC
               MOVE 1 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(4) TO SRC
               MOVE 2 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(5) TO SRC
               MOVE 3 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(7) TO SRC
               MOVE 4 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(8) TO SRC
               MOVE 5 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(9) TO SRC
               MOVE 6 TO P-ROW
               PERFORM SPLIT-LIST
           WHEN "ach_from_decay_series"
               MOVE F(3) TO C-ERR
               IF C-ERR(1:2) = "ok"
                   MOVE "-" TO C-ERR
               END-IF
               UNSTRING F(2) DELIMITED BY ";"
                   INTO PART-A PART-B PART-C
               END-UNSTRING
               MOVE PART-C TO SRC
               MOVE 1 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE PART-A TO SRC
               MOVE 2 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE PART-B TO SRC
               MOVE 3 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(4) TO SRC
               MOVE 4 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(6) TO SRC
               MOVE 5 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(5) TO SRC
               MOVE 6 TO P-ROW
               PERFORM SPLIT-LIST
           WHEN "degree_day_regression"
           WHEN "variable_base_fit"
               MOVE F(2) TO KIND-TEXT
               MOVE F(6) TO C-ERR
               IF C-ERR(1:2) = "ok"
                   MOVE "-" TO C-ERR
               END-IF
               MOVE F(3) TO SRC
               MOVE 1 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(4) TO SRC
               MOVE 2 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(5) TO SRC
               MOVE 3 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(7) TO SRC
               MOVE 4 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(9) TO SRC
               MOVE 5 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(8) TO SRC
               MOVE 6 TO P-ROW
               PERFORM SPLIT-LIST
           WHEN OTHER
               EXIT PARAGRAPH
           END-EVALUATE
           IF KIND-TEXT(1:7) = "cooling"
               MOVE RM-KIND-COOLING TO KIND-ARG
           END-IF
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 8
               MOVE 0 TO R-VAL(IX)
           END-PERFORM
           PERFORM CALL-FN
           ADD 1 TO ROWS
           IF C-ERR(1:1) NOT = "-"
               ADD 1 TO ERR-ROWS
               PERFORM CHECK-ERROR
           ELSE
               PERFORM CHECK-VALUES
           END-IF.

      * Row 1 args, 2 and 3 lists, 4 expected, 5 and 6 scale and k.
       CALL-FN.
           EVALUATE FN-NAME
           WHEN "temperature_bins"
               PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > P-N(3)
                   MOVE P-VAL(3, IX) TO R-VAL(IX)
               END-PERFORM
               CALL STATIC "rm_energybasic_temperature_bins" USING
                   BY REFERENCE P-VAL(2, 1) BY VALUE P-N(2)
                   P-VAL(1, 1) P-VAL(1, 2)
                   BY REFERENCE R-VAL(1) BY VALUE P-N(3) NULL-PTR
                   RETURNING ST
           WHEN "degree_days_from_bins"
               IF F(2)(1:7) = "cooling"
                   MOVE RM-KIND-COOLING TO KIND-ARG
               END-IF
               CALL STATIC "rm_energybasic_degree_days_from_bins" USING
                   BY REFERENCE P-VAL(2, 1) BY VALUE P-N(2)
                   BY REFERENCE P-VAL(3, 1) BY VALUE P-N(3)
                   P-VAL(1, 1) KIND-ARG
                   BY REFERENCE R-VAL(1) BY VALUE NULL-PTR
                   RETURNING ST
           WHEN "bin_energy"
               CALL STATIC "rm_energybasic_bin_energy" USING
                   BY REFERENCE P-VAL(2, 1) BY VALUE P-N(2)
                   BY REFERENCE P-VAL(3, 1) BY VALUE P-N(3)
                   P-VAL(1, 1) P-VAL(1, 2) P-VAL(1, 3)
                   BY REFERENCE R-VAL(1) BY VALUE NULL-PTR
                   RETURNING ST
           WHEN "ach_from_decay_series"
               CALL STATIC "rm_energybasic_ach_from_decay_series" USING
                   BY REFERENCE P-VAL(2, 1) BY VALUE P-N(2)
                   BY REFERENCE P-VAL(3, 1) BY VALUE P-N(3)
                   P-VAL(1, 1)
                   BY REFERENCE R-VAL(1) BY VALUE NULL-PTR
                   RETURNING ST
           WHEN "degree_day_regression"
               CALL STATIC "rm_energybasic_degree_day_regression" USING
                   BY REFERENCE P-VAL(2, 1) BY VALUE P-N(2)
                   BY REFERENCE P-VAL(3, 1) BY VALUE P-N(3)
                   P-VAL(1, 1) KIND-ARG
                   BY REFERENCE R-VAL(1) R-VAL(2) R-VAL(3)
                   BY VALUE NULL-PTR
                   RETURNING ST
           WHEN "variable_base_fit"
               MOVE P-VAL(1, 3) TO STEPS
               CALL STATIC "rm_energybasic_variable_base_fit" USING
                   BY REFERENCE P-VAL(2, 1) BY VALUE P-N(2)
                   BY REFERENCE P-VAL(3, 1) BY VALUE P-N(3)
                   KIND-ARG P-VAL(1, 1) P-VAL(1, 2) STEPS
                   BY REFERENCE R-VAL(1) R-VAL(2) R-VAL(3) R-VAL(4)
                   BY VALUE NULL-PTR
                   RETURNING ST
           END-EVALUATE.

       CHECK-ERROR.
           IF ST = 0
               ADD 1 TO FAILED
               DISPLAY "FAIL: expected an error: " FN-NAME
           ELSE
               CALL STATIC "rm_energybasic_error_kind" USING
                   BY VALUE ST RETURNING KIND-RES
               IF (C-ERR(1:12) = "InvalidInput"
                   AND KIND-RES NOT = RM-INVALID-INPUT)
                  OR (C-ERR(1:7) = "NoValue"
                   AND KIND-RES NOT = RM-NO-VALUE)
                   ADD 1 TO FAILED
                   DISPLAY "FAIL: wrong error kind: " FN-NAME
               END-IF
           END-IF.

       CHECK-VALUES.
           IF ST NOT = 0
               ADD 1 TO FAILED
               DISPLAY "FAIL: status " ST " for " FN-NAME
               EXIT PARAGRAPH
           END-IF
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > P-N(4)
               MOVE P-VAL(4, IX) TO E-O
               MOVE P-VAL(6, 1) TO E-K
               IF P-N(5) >= IX
                   MOVE P-VAL(5, IX) TO E-S
               ELSE
                   MOVE P-VAL(5, 1) TO E-S
               END-IF
               IF FN-NAME = "ach_from_decay_series"
      * the tracer file has k then scale
                   MOVE P-VAL(5, 1) TO E-K
                   MOVE P-VAL(6, 1) TO E-S
               END-IF
               COMPUTE TOL = E-K * EPS * E-S
               COMPUTE DIFF = FUNCTION ABS(R-VAL(IX) - E-O)
               IF DIFF > TOL AND R-VAL(IX) NOT = E-O
                   ADD 1 TO FAILED
                   DISPLAY "FAIL: value " FN-NAME " " IX " "
                       R-VAL(IX) " " E-O
               END-IF
           END-PERFORM.

      * Splits SRC at ',' ';' or space into row P-ROW of P-VAL.
       SPLIT-LIST.
           MOVE 0 TO P-N(P-ROW)
           IF SRC = SPACES OR (SRC(1:1) = "-" AND SRC(2:1) = SPACE)
               EXIT PARAGRAPH
           END-IF
           MOVE 1 TO W-PTR
           PERFORM UNTIL W-PTR > 8000 OR SRC(W-PTR:) = SPACES
               MOVE SPACES TO W-TOK
               UNSTRING SRC DELIMITED BY "," OR ";" OR SPACE
                   INTO W-TOK WITH POINTER W-PTR
               END-UNSTRING
               ADD 1 TO P-N(P-ROW)
               EVALUATE TRUE
               WHEN W-TOK(1:3) = "nan"
                   MOVE 9221120237041090560 TO W-BITS
                   MOVE W-FLOAT TO P-VAL(P-ROW, P-N(P-ROW))
               WHEN W-TOK(1:3) = "inf"
                   MOVE 9218868437227405312 TO W-BITS
                   MOVE W-FLOAT TO P-VAL(P-ROW, P-N(P-ROW))
               WHEN W-TOK(1:4) = "-inf"
                   MOVE -4503599627370496 TO W-BITS
                   MOVE W-FLOAT TO P-VAL(P-ROW, P-N(P-ROW))
               WHEN OTHER
                   COMPUTE P-VAL(P-ROW, P-N(P-ROW)) =
                       FUNCTION NUMVAL-F(W-TOK)
               END-EVALUATE
           END-PERFORM.
