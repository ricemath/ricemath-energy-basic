      * Replays tests/data/neutral_level.tsv (neutral_level, stack_flows)
      * against the C library. Usage: neutral <file>. Exit code 1 when a row fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NEUTRAL.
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
       01 NLEAK PIC 9(18) COMP-5.
       01 INFLOW COMP-2.
       01 GOT COMP-2.
       01 OFFSET-X PIC 9(9) COMP-5.
       01 LAST-IX PIC 9(9) COMP-5.
       01 KX PIC S9(9) COMP-5.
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
               DISPLAY "COBOL NEUTRAL LEVEL TESTS FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "COBOL NEUTRAL LEVEL TESTS PASSED"
           END-IF
           STOP RUN.

       ROW.
           IF FIX-REC(1:1) = "#" OR FIX-REC = SPACES
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F-TAB
           UNSTRING FIX-REC DELIMITED BY TAB-CH INTO
               F(1) F(2) F(3) F(4) F(5) F(6)
           END-UNSTRING
           MOVE F(1) TO FN-NAME
           MOVE F(3) TO C-ERR
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 6
               MOVE 0 TO P-N(IX)
           END-PERFORM
      * Row 1 args, 2 expected, 3 k, 4 scale.
           MOVE F(2) TO SRC
           MOVE 1 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(4) TO SRC
           MOVE 2 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(5) TO SRC
           MOVE 3 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(6) TO SRC
           MOVE 4 TO P-ROW
           PERFORM SPLIT-LIST
           IF P-N(1) < 4 OR (FN-NAME NOT = "neutral_level"
               AND FN-NAME NOT = "stack_flows")
               EXIT PARAGRAPH
           END-IF
           COMPUTE NLEAK = (P-N(1) - 4) / 3
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 8
               MOVE 0 TO R-VAL(IX)
           END-PERFORM
           MOVE 0 TO INFLOW
           IF FN-NAME = "neutral_level"
               CALL STATIC "rm_energybasic_neutral_level" USING
                   BY REFERENCE P-VAL(1, 5) BY VALUE NLEAK
                   P-VAL(1, 1) P-VAL(1, 2) P-VAL(1, 3) P-VAL(1, 4)
                   BY REFERENCE R-VAL(1) BY VALUE NULL-PTR
                   RETURNING ST
           ELSE
               CALL STATIC "rm_energybasic_stack_flows" USING
                   BY REFERENCE P-VAL(1, 5) BY VALUE NLEAK
                   P-VAL(1, 1) P-VAL(1, 2) P-VAL(1, 3) P-VAL(1, 4)
                   BY REFERENCE R-VAL(1) BY VALUE NLEAK
                   BY REFERENCE INFLOW BY VALUE NULL-PTR
                   RETURNING ST
           END-IF
           ADD 1 TO ROWS
           IF C-ERR(1:2) NOT = "ok"
               ADD 1 TO ERR-ROWS
               IF ST = 0
                   ADD 1 TO FAILED
                   DISPLAY "FAIL: expected an error: " FN-NAME
               END-IF
           ELSE
               PERFORM CHECK-VALUES
           END-IF.

      * neutral_level writes the level only. stack_flows writes the flows,
      * and the inflow goes to INFLOW. The level of the file is not an output.
       CHECK-VALUES.
           IF ST NOT = 0
               ADD 1 TO FAILED
               DISPLAY "FAIL: status " ST " for " FN-NAME
               EXIT PARAGRAPH
           END-IF
           IF FN-NAME = "stack_flows"
               MOVE 2 TO OFFSET-X
           ELSE
               MOVE 0 TO OFFSET-X
           END-IF
           MOVE P-N(2) TO LAST-IX
           IF FN-NAME = "neutral_level"
               MOVE 1 TO LAST-IX
           END-IF
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > LAST-IX
               IF FN-NAME = "stack_flows" AND IX = 1
                   CONTINUE
               ELSE
                   COMPUTE KX = IX - OFFSET-X
                   PERFORM COMPARE-ONE
               END-IF
           END-PERFORM.

       COMPARE-ONE.
           MOVE P-VAL(2, IX) TO E-O
           MOVE P-VAL(3, IX) TO E-K
           MOVE P-VAL(4, IX) TO E-S
           COMPUTE TOL = E-K * EPS * E-S
           IF FN-NAME = "stack_flows" AND IX = 2
               MOVE INFLOW TO GOT
           ELSE
               MOVE R-VAL(KX) TO GOT
           END-IF
           COMPUTE DIFF = FUNCTION ABS(GOT - E-O)
           IF DIFF > TOL AND GOT NOT = E-O
               ADD 1 TO FAILED
               DISPLAY "FAIL: value " FN-NAME " " IX " " GOT " " E-O
           END-IF.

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
