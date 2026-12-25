      * Replays the rows of the fixture file through the C library
      * from COBOL, then checks that bad input gives a status and
      * that the program goes on. Usage: check <path of values.tsv>
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RMEBCHECK.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIX ASSIGN TO DYNAMIC FIX-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS FIX-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD FIX.
       01 FIX-REC PIC X(8000).
       WORKING-STORAGE SECTION.
       COPY RMEBCONS.
       COPY RMEBTYPE.
       01 FIX-PATH PIC X(512).
       01 FIX-STATUS PIC XX.
       01 TAB-CH PIC X VALUE X"09".
       01 NULL-PTR USAGE POINTER VALUE NULL.
       01 C-FN PIC X(40).
       01 C-VARIANT PIC X(40).
       01 C-ARGS PIC X(400).
       01 C-LIST PIC X(8000).
       01 C-ERR PIC X(80).
       01 C-O PIC X(80).
       01 C-SCALE PIC X(80).
       01 C-K PIC X(80).
       01 FN-NAME PIC X(40).
       01 LIST-1 PIC X(8000).
       01 LIST-2 PIC X(8000).
       01 W-TEXT PIC X(8000).
       01 W-TOK PIC X(100).
       01 W-PTR PIC 9(9) COMP-5.
       01 W-N PIC 9(9) COMP-5.
      * The IEEE bit pattern of nan, inf and -inf, read as a double.
       01 W-BITS PIC S9(18) COMP-5.
       01 W-FLOAT REDEFINES W-BITS COMP-2.
       01 W-VALS.
          05 W-VAL COMP-2 OCCURS 1000.
       01 A-TAB.
          05 A-VAL COMP-2 OCCURS 20.
       01 L1-TAB.
          05 L1-VAL COMP-2 OCCURS 1000.
       01 L2-TAB.
          05 L2-VAL COMP-2 OCCURS 1000.
       01 V2-TAB.
          05 V2-VAL COMP-2 OCCURS 2.
       01 N1 PIC 9(18) COMP-5.
       01 N2 PIC 9(18) COMP-5.
       01 NA PIC 9(9) COMP-5.
       01 R-VAL COMP-2.
       01 EXPECT-O COMP-2.
       01 EXPECT-SCALE COMP-2.
       01 EXPECT-K COMP-2.
       01 EPS COMP-2.
       01 TOL COMP-2.
       01 DIFF COMP-2.
       01 ST PIC S9(9) COMP-5.
       01 KIND-RES PIC S9(9) COMP-5.
       01 KIND-ARG PIC S9(9) COMP-5.
       01 METHOD-ARG PIC S9(9) COMP-5.
       01 ARGC PIC 9(9) COMP-5.
       01 KNOWN PIC 9 VALUE 0.
       01 ROWS PIC 9(9) VALUE 0.
       01 ERR-ROWS PIC 9(9) VALUE 0.
       01 SKIPPED PIC 9(9) VALUE 0.
       01 FAILED PIC 9(9) VALUE 0.
       01 SMOKED PIC 9(9) VALUE 0.
       01 IX PIC 9(9) COMP-5.
       01 PICK PIC 9(9) COMP-5.
       01 EOF-FLAG PIC 9 VALUE 0.
       01 BAD-F COMP-2.
       01 TXT-PTR USAGE POINTER.
      * GnuCOBOL calls a STATIC entry without a prototype, so C promotes
      * a COMP-1 argument to double. A C float is read from the low 32 bits
      * of the first register, so each float goes in the low bits of a COMP-2.
       01 F32-A-BITS PIC S9(18) COMP-5.
       01 F32-A REDEFINES F32-A-BITS COMP-2.
       01 F32-B-BITS PIC S9(18) COMP-5.
       01 F32-B REDEFINES F32-B-BITS COMP-2.
       01 F32-C-BITS PIC S9(18) COMP-5.
       01 F32-C REDEFINES F32-C-BITS COMP-2.
       01 F32-R COMP-1.
       01 LINK-ZERO PIC S9(9) COMP-5 VALUE 0.
       01 SHOW-F PIC -9(9).9(9).
       LINKAGE SECTION.
       01 TXT-BUF PIC X(64).
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT FIX-PATH FROM COMMAND-LINE
           IF FIX-PATH = SPACES
               DISPLAY "usage: check <values.tsv>"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           COMPUTE EPS = 2 ** -52
           OPEN INPUT FIX
           IF FIX-STATUS NOT = "00"
               DISPLAY "check: cannot open the fixture file"
               MOVE 2 TO RETURN-CODE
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
               " skipped: " SKIPPED " failed: " FAILED
           PERFORM CHECK-SMOKE
           PERFORM CHECK-REJECTS
           PERFORM CHECK-F32
           PERFORM CHECK-TEXT
           IF ROWS < 500 OR FAILED > 0
               DISPLAY "COBOL TESTS FAILED"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "COBOL TESTS PASSED"
           STOP RUN.

       ROW.
           IF FIX-REC(1:1) = "#" OR FIX-REC(1:8) = "function"
              OR FIX-REC = SPACES
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO C-FN C-VARIANT C-ARGS C-LIST C-ERR C-O
               C-SCALE C-K
           UNSTRING FIX-REC DELIMITED BY TAB-CH INTO
               C-FN C-VARIANT C-ARGS C-LIST C-ERR C-O C-SCALE C-K
           END-UNSTRING
           MOVE C-FN TO FN-NAME
           MOVE C-ARGS TO W-TEXT
           PERFORM PARSE-NUMBERS
           MOVE W-N TO NA
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > NA
               MOVE W-VAL(IX) TO A-VAL(IX)
           END-PERFORM
           MOVE SPACES TO LIST-1 LIST-2
           MOVE 0 TO N1 N2
           IF NOT (C-LIST(1:1) = "-" AND C-LIST(2:1) = SPACE)
               UNSTRING C-LIST DELIMITED BY "|" INTO LIST-1 LIST-2
               END-UNSTRING
               MOVE LIST-1 TO W-TEXT
               PERFORM PARSE-NUMBERS
               MOVE W-N TO N1
               PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > N1
                   MOVE W-VAL(IX) TO L1-VAL(IX)
               END-PERFORM
               IF LIST-2 NOT = SPACES
                   MOVE LIST-2 TO W-TEXT
                   PERFORM PARSE-NUMBERS
                   MOVE W-N TO N2
                   PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > N2
                       MOVE W-VAL(IX) TO L2-VAL(IX)
                   END-PERFORM
               END-IF
           END-IF
           MOVE 0 TO KNOWN ST
           MOVE 0 TO R-VAL
           MOVE 1 TO PICK
           IF C-VARIANT = "mass" OR C-VARIANT = "short"
              OR C-VARIANT = "n" OR C-VARIANT = "r2"
               MOVE 2 TO PICK
           END-IF
           PERFORM CALL-FIXTURE
           IF KNOWN = 0
               PERFORM CALL-SPECIAL
           END-IF
           IF KNOWN = 0
               ADD 1 TO SKIPPED
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO ROWS
           IF C-ERR(1:1) NOT = "-"
               ADD 1 TO ERR-ROWS
               PERFORM CHECK-ERROR-ROW
           ELSE
               PERFORM CHECK-VALUE-ROW
           END-IF.

       CHECK-ERROR-ROW.
           IF ST = 0
               ADD 1 TO FAILED
               DISPLAY "FAIL: expected an error: " FN-NAME
           ELSE
               CALL STATIC "rm_energybasic_error_kind" USING
                   BY VALUE ST RETURNING KIND-RES
               IF C-ERR(1:7) = "NoValue" AND KIND-RES NOT = RM-NO-VALUE
                   ADD 1 TO FAILED
                   DISPLAY "FAIL: expected NoValue: " FN-NAME
               END-IF
               IF C-ERR(1:12) = "InvalidInput"
                  AND KIND-RES NOT = RM-INVALID-INPUT
                   ADD 1 TO FAILED
                   DISPLAY "FAIL: expected InvalidInput: " FN-NAME
               END-IF
           END-IF.

       CHECK-VALUE-ROW.
           COMPUTE EXPECT-O = FUNCTION NUMVAL-F(C-O)
           COMPUTE EXPECT-SCALE = FUNCTION NUMVAL-F(C-SCALE)
           COMPUTE EXPECT-K = FUNCTION NUMVAL-F(C-K)
           COMPUTE TOL = EXPECT-K * EPS * EXPECT-SCALE
           COMPUTE DIFF = FUNCTION ABS(R-VAL - EXPECT-O)
           IF ST NOT = 0
               ADD 1 TO FAILED
               DISPLAY "FAIL: status " ST " for " FN-NAME
           ELSE
      * A signed zero equals zero: decimal arithmetic of COMP-2 keeps -0.
               IF DIFF > TOL AND R-VAL NOT = EXPECT-O
                   ADD 1 TO FAILED
                   DISPLAY "FAIL: value " FN-NAME " "
                       R-VAL " " EXPECT-O
               END-IF
           END-IF.

      * Splits W-TEXT at ';' into W-VAL; W-N is the count.
       PARSE-NUMBERS.
           MOVE 0 TO W-N
           IF W-TEXT(1:1) = "-" AND W-TEXT(2:1) = SPACE
               EXIT PARAGRAPH
           END-IF
           IF W-TEXT(1:2) = "()" OR W-TEXT = SPACES
               EXIT PARAGRAPH
           END-IF
           MOVE 1 TO W-PTR
           PERFORM UNTIL W-PTR > 8000
               OR W-TEXT(W-PTR:) = SPACES
               MOVE SPACES TO W-TOK
               UNSTRING W-TEXT DELIMITED BY ";" OR SPACE
                   INTO W-TOK WITH POINTER W-PTR
               END-UNSTRING
               ADD 1 TO W-N
               EVALUATE TRUE
               WHEN W-TOK(1:3) = "nan"
                   MOVE 9221120237041090560 TO W-BITS
                   MOVE W-FLOAT TO W-VAL(W-N)
               WHEN W-TOK(1:3) = "inf"
                   MOVE 9218868437227405312 TO W-BITS
                   MOVE W-FLOAT TO W-VAL(W-N)
               WHEN W-TOK(1:4) = "-inf"
                   MOVE -4503599627370496 TO W-BITS
                   MOVE W-FLOAT TO W-VAL(W-N)
               WHEN OTHER
                   COMPUTE W-VAL(W-N) = FUNCTION NUMVAL-F(W-TOK)
               END-EVALUATE
           END-PERFORM.

       CALL-SPECIAL.
           EVALUATE FN-NAME
           WHEN "hdd_hourly"
               CALL STATIC "rm_energybasic_hdd_hourly" USING
                   BY REFERENCE L1-VAL(1) BY VALUE N1 A-VAL(1)
                   BY REFERENCE R-VAL BY VALUE NULL-PTR
                   RETURNING ST
               MOVE 1 TO KNOWN
           WHEN "cdd_hourly"
               CALL STATIC "rm_energybasic_cdd_hourly" USING
                   BY REFERENCE L1-VAL(1) BY VALUE N1 A-VAL(1)
                   BY REFERENCE R-VAL BY VALUE NULL-PTR
                   RETURNING ST
               MOVE 1 TO KNOWN
           WHEN "degree_day_sum"
               MOVE RM-KIND-HEATING TO KIND-ARG
               IF C-VARIANT(1:7) = "cooling"
                   MOVE RM-KIND-COOLING TO KIND-ARG
               END-IF
               MOVE RM-METHOD-MEAN TO METHOD-ARG
               IF C-VARIANT(9:10) = "met_office"
                   MOVE RM-METHOD-MET-OFFICE TO METHOD-ARG
               END-IF
               IF C-VARIANT(9:11) = "single_sine"
                   MOVE RM-METHOD-SINGLE-SINE TO METHOD-ARG
               END-IF
               DIVIDE N1 BY 2 GIVING N2
               CALL STATIC "rm_energybasic_degree_day_sum" USING
                   BY REFERENCE L1-VAL(1) BY VALUE N2 A-VAL(1)
                   KIND-ARG METHOD-ARG
                   BY REFERENCE R-VAL BY VALUE NULL-PTR
                   RETURNING ST
               MOVE 1 TO KNOWN
           WHEN "two_node_steady"
               PERFORM LOAD-NET
               CALL STATIC "rm_energybasic_two_node_steady" USING
                   BY REFERENCE RM-TWO-NODE
                   BY VALUE A-VAL(6) A-VAL(7) A-VAL(8)
                   BY REFERENCE V2-TAB BY VALUE NULL-PTR
                   RETURNING ST
               MOVE V2-VAL(PICK) TO R-VAL
               MOVE 1 TO KNOWN
           WHEN "two_node_time_constants"
               PERFORM LOAD-NET
               CALL STATIC "rm_energybasic_two_node_time_constants"
                   USING BY REFERENCE RM-TWO-NODE V2-TAB
                   BY VALUE NULL-PTR
                   RETURNING ST
               MOVE V2-VAL(PICK) TO R-VAL
               MOVE 1 TO KNOWN
           WHEN "two_node_step"
               PERFORM LOAD-NET
               CALL STATIC "rm_energybasic_two_node_step" USING
                   BY REFERENCE RM-TWO-NODE
                   BY VALUE A-VAL(6)
                   BY REFERENCE A-VAL(7)
                   BY VALUE A-VAL(9) A-VAL(10) A-VAL(11)
                   BY REFERENCE V2-TAB BY VALUE NULL-PTR
                   RETURNING ST
               MOVE V2-VAL(PICK) TO R-VAL
               MOVE 1 TO KNOWN
           WHEN "power_law_fit"
               CALL STATIC "rm_energybasic_power_law_fit" USING
                   BY REFERENCE L1-VAL(1) BY VALUE N1
                   BY REFERENCE L2-VAL(1) BY VALUE N2
                   BY REFERENCE RM-FIT-RESULT BY VALUE NULL-PTR
                   RETURNING ST
               EVALUATE C-VARIANT
                   WHEN "c" MOVE RM-FIT-C TO R-VAL
                   WHEN "n" MOVE RM-FIT-N TO R-VAL
                   WHEN OTHER MOVE RM-FIT-R-SQUARED TO R-VAL
               END-EVALUATE
               MOVE 1 TO KNOWN
           END-EVALUATE.

       LOAD-NET.
           MOVE A-VAL(1) TO RM-TN-C-AIR
           MOVE A-VAL(2) TO RM-TN-C-MASS
           MOVE A-VAL(3) TO RM-TN-G-AIR-OUT
           MOVE A-VAL(4) TO RM-TN-G-AIR-MASS
           MOVE A-VAL(5) TO RM-TN-G-MASS-OUT.

       COPY dispatch.

      * Each function without a fixture row is called once with
      * plain inputs. The status must be a known code.
       CHECK-SMOKE.
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 20
               COMPUTE A-VAL(IX) = 1.5 + IX
           END-PERFORM
           MOVE "cdd_single_sine_horizontal" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "cdd_single_sine_vertical" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "cdd_double_sine_horizontal" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "cdd_double_sine_vertical" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "hdd_single_triangle" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "hdd_double_triangle" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "cdd_single_triangle" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "cdd_double_triangle" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "ach_from_decay" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "ach_from_constant_injection" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "hdd_monthly_hitchin" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "cdd_monthly_hitchin" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "wind_speed_power_law" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "wind_speed_log_law" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "wind_speed_site" TO FN-NAME
           PERFORM SMOKE-ONE
           MOVE "wind_pressure_at_height" TO FN-NAME
           PERFORM SMOKE-ONE
           DISPLAY "functions called once: " SMOKED.

       SMOKE-ONE.
           MOVE 0 TO ARGC ST
           PERFORM CALL-SMOKE
           ADD 1 TO SMOKED
           IF ARGC = 0
               ADD 1 TO FAILED
               DISPLAY "FAIL: not called: " FN-NAME
           ELSE
               CALL STATIC "rm_energybasic_error_kind" USING
                   BY VALUE ST RETURNING KIND-RES
               IF KIND-RES < 0 OR KIND-RES > 5
                   ADD 1 TO FAILED
                   DISPLAY "FAIL: bad status " ST " " FN-NAME
               END-IF
           END-IF.

      * Input that the C library rejects gives a status; the
      * program goes on.
       CHECK-REJECTS.
           MOVE 5 TO A-VAL(1)
           MOVE 1 TO A-VAL(2)
           MOVE 15 TO A-VAL(3)
           MOVE 0 TO R-VAL
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE A-VAL(1) A-VAL(2) A-VAL(3)
               BY REFERENCE R-VAL BY VALUE NULL-PTR
               RETURNING ST
           CALL STATIC "rm_energybasic_error_kind" USING
               BY VALUE ST RETURNING KIND-RES
           IF ST = 0 OR KIND-RES NOT = RM-INVALID-INPUT
               ADD 1 TO FAILED
               DISPLAY "FAIL: hdd_mean t_max below t_min"
           END-IF
           IF R-VAL NOT = 0
               ADD 1 TO FAILED
               DISPLAY "FAIL: result written on error"
           END-IF
      * The detail struct names the field and the C position.
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE A-VAL(1) A-VAL(2) A-VAL(3)
               BY REFERENCE R-VAL RM-ERROR-DETAIL
               RETURNING ST
           IF ST = 0 OR RM-DETAIL-CODE NOT = ST
               ADD 1 TO FAILED
               DISPLAY "FAIL: detail code"
           END-IF
      * Not a number.
           COMPUTE BAD-F = 0
           MOVE 1 TO A-VAL(1)
           MOVE 0 TO N1
           CALL STATIC "rm_energybasic_hdd_hourly" USING
               BY REFERENCE L1-VAL(1) BY VALUE N1 A-VAL(3)
               BY REFERENCE R-VAL BY VALUE NULL-PTR
               RETURNING ST
           IF ST = 0
               ADD 1 TO FAILED
               DISPLAY "FAIL: hdd_hourly empty array"
           END-IF
      * Null pointer for a result.
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE A-VAL(1) A-VAL(1) A-VAL(3)
               BY VALUE NULL-PTR NULL-PTR
               RETURNING ST
           CALL STATIC "rm_energybasic_error_kind" USING
               BY VALUE ST RETURNING KIND-RES
           IF KIND-RES NOT = RM-NULL-POINTER
               ADD 1 TO FAILED
               DISPLAY "FAIL: null result pointer"
           END-IF
      * Good input after errors.
           MOVE 0 TO A-VAL(1)
           MOVE 10 TO A-VAL(2)
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE A-VAL(1) A-VAL(2) A-VAL(3)
               BY REFERENCE R-VAL BY VALUE NULL-PTR
               RETURNING ST
           COMPUTE DIFF = FUNCTION ABS(R-VAL - 10)
           IF ST NOT = 0 OR DIFF > 1.0E-12
               ADD 1 TO FAILED
               DISPLAY "FAIL: good input after errors"
           END-IF.

      * float is COMP-1.
       CHECK-F32.
      * IEEE single bits of 0.0, 10.0 and 15.0.
           MOVE 0 TO F32-A-BITS
           MOVE 1092616192 TO F32-B-BITS
           MOVE 1097859072 TO F32-C-BITS
           MOVE 0 TO F32-R
           CALL STATIC "rm_energybasic_hdd_mean_f32" USING
               BY VALUE F32-A F32-B F32-C
               BY REFERENCE F32-R BY VALUE NULL-PTR
               RETURNING ST
           COMPUTE DIFF = FUNCTION ABS(F32-R - 10)
           IF ST NOT = 0 OR DIFF > 1.0E-5
               ADD 1 TO FAILED
               DISPLAY "FAIL: hdd_mean_f32 " ST " " F32-R
           END-IF.

       CHECK-TEXT.
           CALL STATIC "rm_energybasic_version" RETURNING TXT-PTR
           SET ADDRESS OF TXT-BUF TO TXT-PTR
           IF TXT-BUF(1:1) = SPACE OR TXT-BUF(1:1) = LOW-VALUE
               ADD 1 TO FAILED
               DISPLAY "FAIL: version text"
           END-IF
           CALL STATIC "rm_energybasic_error_kind_name" USING
               BY VALUE RM-INVALID-INPUT RETURNING TXT-PTR
           SET ADDRESS OF TXT-BUF TO TXT-PTR
           IF TXT-BUF(1:13) NOT = "invalid_input"
               ADD 1 TO FAILED
               DISPLAY "FAIL: error_kind_name"
           END-IF.
