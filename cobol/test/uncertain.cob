      * Replays tests/data/uncertain_reference.tsv through the -U entries of RMEBUNC
      * (C _propagate exports): std_dev and gradient must match the table.
      * Then checks identity correlation, exact inputs and the error status.
      * Usage: uncertain <path of uncertain_reference.tsv>
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RMEBUNCHK.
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
       COPY RMEBUDAT.
       01 FIX-PATH PIC X(512).
       01 FIX-STATUS PIC XX.
       01 TAB-CH PIC X VALUE X"09".
       01 FN-NAME PIC X(40).
       01 C-VALUES PIC X(2000).
       01 C-STD PIC X(2000).
       01 C-GRAD PIC X(4000).
       01 C-OUT PIC X(200).
       01 W-TEXT PIC X(4000).
       01 W-TOK PIC X(200).
       01 W-PTR PIC 9(9) COMP-5.
       01 W-N PIC 9(9) COMP-5.
       01 W-LIST.
          05 W-VAL-X COMP-2 OCCURS 20.
       01 W-I PIC 9(9) COMP-5.
       01 ARGC PIC 9(9) COMP-5.
       01 OUT-POS PIC 9(9) COMP-5.
       01 EXPECT COMP-2.
       01 DIFF COMP-2.
       01 TOL COMP-2.
       01 SUMSQ COMP-2.
       01 EOF-FLAG PIC 9 VALUE 0.
       01 ROWS PIC 9(9) VALUE 0.
       01 FAILED PIC 9(9) VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT FIX-PATH FROM COMMAND-LINE
           IF FIX-PATH = SPACES
               DISPLAY "usage: uncertain <uncertain_reference.tsv>"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           OPEN INPUT FIX
           IF FIX-STATUS NOT = "00"
               DISPLAY "uncertain: cannot open the reference file"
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
           PERFORM CHECK-EXACT
           PERFORM CHECK-CORRELATION
           PERFORM CHECK-ERRORS
           DISPLAY "rows replayed: " ROWS " failed: " FAILED
           IF ROWS < 100 OR FAILED > 0
               DISPLAY "COBOL UNCERTAIN TESTS FAILED"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "COBOL UNCERTAIN TESTS PASSED"
           STOP RUN.

       ROW.
           IF FIX-REC(1:1) = "#" OR FIX-REC = SPACES
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO FN-NAME C-VALUES C-STD C-GRAD C-OUT
           UNSTRING FIX-REC DELIMITED BY TAB-CH INTO
               FN-NAME C-VALUES C-STD C-GRAD C-OUT
           END-UNSTRING
           MOVE 0 TO ARGC
           PERFORM CALL-U-NAME
           IF ARGC = 0
               DISPLAY "no -U entry for " FN-NAME
               ADD 1 TO FAILED
               EXIT PARAGRAPH
           END-IF
           MOVE C-VALUES TO W-TEXT
           PERFORM LOAD-LIST
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > ARGC
               MOVE W-VAL-X(W-I) TO UNC-V(W-I)
           END-PERFORM
           MOVE C-STD TO W-TEXT
           PERFORM LOAD-LIST
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > ARGC
               MOVE W-VAL-X(W-I) TO UNC-S(W-I)
           END-PERFORM
           SET UNC-CORR-PTR TO NULL
           PERFORM CALL-U
           ADD 1 TO ROWS
           IF UNC-STATUS NOT = RM-OK
               DISPLAY FN-NAME " status " UNC-STATUS
               ADD 1 TO FAILED
               EXIT PARAGRAPH
           END-IF
           COMPUTE EXPECT = FUNCTION NUMVAL-F(C-OUT(1:30))
           MOVE UNC-OS(OUT-POS) TO DIFF
           PERFORM COMPARE
           MOVE C-GRAD TO W-TEXT
           PERFORM LOAD-LIST
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > ARGC
               MOVE W-VAL-X(W-I) TO EXPECT
               MOVE UNC-G((OUT-POS - 1) * ARGC + W-I) TO DIFF
               PERFORM COMPARE
           END-PERFORM.

      * DIFF holds the computed number, EXPECT the reference.
       COMPARE.
           COMPUTE TOL = 1.0E-9 * FUNCTION ABS(EXPECT) + 1.0E-12
           IF FUNCTION ABS(DIFF - EXPECT) > TOL
               DISPLAY FN-NAME " mismatch: " DIFF " expected " EXPECT
               ADD 1 TO FAILED
           END-IF.

       LOAD-LIST.
           MOVE 1 TO W-PTR
           MOVE 0 TO W-N
           PERFORM UNTIL W-PTR > 4000 OR W-N >= 20
               MOVE SPACES TO W-TOK
               UNSTRING W-TEXT DELIMITED BY "," OR SPACE
                   INTO W-TOK WITH POINTER W-PTR
               END-UNSTRING
               IF W-TOK = SPACES
                   EXIT PERFORM
               END-IF
               ADD 1 TO W-N
      * NUMVAL-F reads 30 characters at most: GnuCOBOL 3.1 gives 0 for longer text.
               COMPUTE W-VAL-X(W-N) = FUNCTION NUMVAL-F(W-TOK(1:30))
           END-PERFORM.

      * All inputs exact: every deviation is zero, so std_dev is zero.
       CHECK-EXACT.
           MOVE 2 TO UNC-V(1)
           MOVE 12 TO UNC-V(2)
           MOVE 8 TO UNC-V(3)
           MOVE 0 TO UNC-S(1) UNC-S(2) UNC-S(3)
           SET UNC-CORR-PTR TO NULL
           PERFORM HDD-MEAN-U
           IF UNC-STATUS NOT = RM-OK OR UNC-OS(1) NOT = 0
               DISPLAY "exact inputs: std_dev not zero"
               ADD 1 TO FAILED
           END-IF.

      * An explicit correlation matrix: var = sum g(i) g(j) s(i) s(j) r(i,j).
       CHECK-CORRELATION.
           MOVE 21 TO UNC-V(1)
           MOVE 600 TO UNC-V(2)
           MOVE 200 TO UNC-V(3)
           MOVE 0.5 TO UNC-S(1)
           MOVE 30 TO UNC-S(2)
           MOVE 5 TO UNC-S(3)
           SET UNC-CORR-PTR TO NULL
           PERFORM BALANCE-POINT-U
           IF UNC-STATUS NOT = RM-OK
               ADD 1 TO FAILED
           END-IF
           MOVE UNC-OS(1) TO EXPECT
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > 9
               MOVE 0 TO UNC-R(W-I)
           END-PERFORM
           MOVE 1 TO UNC-R(1) UNC-R(5) UNC-R(9)
           SET UNC-CORR-PTR TO ADDRESS OF UNC-CORR
           PERFORM BALANCE-POINT-U
           MOVE UNC-OS(1) TO DIFF
           PERFORM COMPARE
           MOVE 0.3 TO UNC-R(2) UNC-R(4)
           PERFORM BALANCE-POINT-U
           MOVE 0 TO SUMSQ
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > 3
               PERFORM VARYING W-N FROM 1 BY 1 UNTIL W-N > 3
                   COMPUTE SUMSQ = SUMSQ + UNC-G(W-I) * UNC-G(W-N)
                       * UNC-S(W-I) * UNC-S(W-N)
                       * UNC-R((W-I - 1) * 3 + W-N)
               END-PERFORM
           END-PERFORM
           COMPUTE EXPECT = FUNCTION SQRT(SUMSQ)
           MOVE UNC-OS(1) TO DIFF
           PERFORM COMPARE.

      * A negative deviation is an error and the detail names std_dev.
       CHECK-ERRORS.
           SET UNC-CORR-PTR TO NULL
           MOVE -1 TO UNC-S(1)
           PERFORM BALANCE-POINT-U
           IF UNC-STATUS = RM-OK OR RM-DETAIL-FIELD(1:7) NOT = "std_dev"
               DISPLAY "negative deviation: error does not name std_dev"
               ADD 1 TO FAILED
           END-IF.

       COPY RMEBUNC.
       COPY uncertain_dispatch.
