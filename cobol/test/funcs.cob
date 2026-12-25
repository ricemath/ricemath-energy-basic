      * Replays reference files of tests/data/ against the C library.
      * Usage: funcs <mode> <file>. Modes: net (rc_network.tsv), iso (iso13790.tsv),
      * rc1 (rc1_series.tsv), rc2 (rc2_series.tsv), hitchin (hitchin.tsv).
      * Functions: rc_network_steady, rc_network_time_constants, rc_network_step_exact,
      * rc_network_step_cn, iso13790_5r1c_step_cn, iso13790_5r1c_step_exact,
      * iso13790_5r1c_demand_cn, rc1_simulate, rc1_heat_for_setpoints,
      * two_node_simulate, degree_days_hitchin_months.
      * The first valid row of each function is run again with one bad input, and
      * the C library must answer with a status other than 0.
      * Exit code 1 when a row fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCS.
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
       01 MODE-NAME PIC X(16).
       01 FIX-NAME PIC X(256).
       01 FIX-STATUS PIC XX.
       01 EOF-FLAG PIC 9 VALUE 0.
       01 TAB-CH PIC X VALUE X"09".
       01 NULL-PTR USAGE POINTER VALUE NULL.
       01 F-TAB.
          05 F PIC X(8000) OCCURS 9.
       01 G-TAB.
          05 G PIC X(8000) OCCURS 8.
       01 FN-NAME PIC X(40).
       01 VARNT PIC X(16).
       01 C-ERR PIC X(80).
       01 SRC PIC X(8000).
       01 W-TOK PIC X(100).
       01 W-PTR PIC 9(9) COMP-5.
       01 P-ROW PIC 9(9) COMP-5.
       01 W-BITS PIC S9(18) COMP-5.
       01 W-FLOAT REDEFINES W-BITS COMP-2.
       01 PARSED.
          05 P-ROWS OCCURS 10.
             10 P-N PIC 9(18) COMP-5.
             10 P-VAL COMP-2 OCCURS 1000.
       01 OUT-TAB.
          05 R-VAL COMP-2 OCCURS 1100.
       01 BLD.
          05 B-VAL COMP-2 OCCURS 6.
       01 INP.
          05 I-VAL COMP-2 OCCURS 5.
       01 STB.
          05 S-VAL COMP-2 OCCURS 4.
       01 NETW.
          05 N-VAL COMP-2 OCCURS 5.
       01 ST2.
          05 T2-VAL COMP-2 OCCURS 2.
       01 A-CAP.
          05 CAP-V COMP-2 OCCURS 8.
       01 A-GO.
          05 GO-V COMP-2 OCCURS 8.
       01 A-G.
          05 GG-V COMP-2 OCCURS 64.
       01 A-HEAT.
          05 HEAT-V COMP-2 OCCURS 8.
       01 A-STATE.
          05 STATE-V COMP-2 OCCURS 8.
       01 L-OUT.
          05 LO-V COMP-2 OCCURS 1000.
       01 L-A.
          05 LA-V COMP-2 OCCURS 1000.
       01 L-B.
          05 LB-V COMP-2 OCCURS 1000.
       01 L-C.
          05 LC-V COMP-2 OCCURS 1000.
       01 MON.
          05 M-VAL COMP-2 OCCURS 2.
       01 ST PIC S9(9) COMP-5.
       01 KIND-ARG PIC S9(9) COMP-5.
       01 NN PIC 9(18) COMP-5.
       01 LEN-A PIC 9(18) COMP-5.
       01 LEN-B PIC 9(18) COMP-5.
       01 LEN-C PIC 9(18) COMP-5.
       01 LEN-O PIC 9(18) COMP-5.
       01 NODE PIC 9(9) COMP-5.
       01 EPS COMP-2.
       01 TOL COMP-2.
       01 DIFF COMP-2.
       01 E-O COMP-2.
       01 E-K COMP-2.
       01 E-S COMP-2.
       01 GOT COMP-2.
       01 SCL COMP-2.
       01 NAN-V COMP-2.
       01 REL-11 COMP-2.
       01 REL-12 COMP-2.
       01 IX PIC 9(9) COMP-5.
       01 JX PIC 9(9) COMP-5.
       01 NWANT PIC 9(9) COMP-5.
       01 ROWS PIC 9(9) VALUE 0.
       01 ERR-ROWS PIC 9(9) VALUE 0.
       01 BAD-ROWS PIC 9(9) VALUE 0.
       01 FAILED PIC 9(9) VALUE 0.
       01 BAD-SEEN.
          05 SEEN PIC 9 OCCURS 12 VALUE 0.
       01 BAD-IX PIC 9(9) COMP-5.
       01 DO-BAD PIC 9 VALUE 0.
       01 SKIP-ROW PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           COMPUTE EPS = 2 ** -52
           COMPUTE REL-11 = 1 / (10 ** 11)
           COMPUTE REL-12 = 1 / (10 ** 12)
           MOVE 9221120237041090560 TO W-BITS
           MOVE W-FLOAT TO NAN-V
           ACCEPT MODE-NAME FROM ARGUMENT-VALUE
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
           DISPLAY MODE-NAME " rows replayed: " ROWS " error rows: "
               ERR-ROWS " bad-input checks: " BAD-ROWS
               " failed: " FAILED
           IF ROWS = 0 OR BAD-ROWS = 0 OR FAILED > 0
               DISPLAY "COBOL FUNCS TESTS FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "COBOL FUNCS TESTS PASSED"
           END-IF
           STOP RUN.

       ROW.
           IF FIX-REC(1:1) = "#" OR FIX-REC = SPACES
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F-TAB
           UNSTRING FIX-REC DELIMITED BY TAB-CH INTO
               F(1) F(2) F(3) F(4) F(5) F(6) F(7) F(8) F(9)
           END-UNSTRING
           MOVE F(1) TO FN-NAME
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 10
               MOVE 0 TO P-N(IX)
           END-PERFORM
           MOVE 0 TO SKIP-ROW
           MOVE SPACES TO C-ERR
           EVALUATE MODE-NAME
           WHEN "net"
               PERFORM LOAD-NET
           WHEN "iso"
               PERFORM LOAD-ISO
           WHEN "rc1"
               PERFORM LOAD-RC1
           WHEN "rc2"
               PERFORM LOAD-RC2
           WHEN "hitchin"
               PERFORM LOAD-HITCHIN
           END-EVALUATE
           IF SKIP-ROW = 1 OR FN-NAME = "function"
               EXIT PARAGRAPH
           END-IF
           MOVE 0 TO DO-BAD
           PERFORM CALL-IT
           ADD 1 TO ROWS
           IF C-ERR NOT = SPACES
               ADD 1 TO ERR-ROWS
               IF ST = 0
                   ADD 1 TO FAILED
                   DISPLAY "FAIL: expected an error: " FN-NAME
               END-IF
           ELSE
               IF ST NOT = 0
                   ADD 1 TO FAILED
                   DISPLAY "FAIL: status " ST " for " FN-NAME
               ELSE
                   PERFORM CHECK-VALUES
                   PERFORM BAD-CHECK
               END-IF
           END-IF.

      * One run with one bad input for the first valid row of each function.
       BAD-CHECK.
           PERFORM FIND-BAD-IX
           IF SEEN(BAD-IX) = 1
               EXIT PARAGRAPH
           END-IF
           MOVE 1 TO SEEN(BAD-IX)
           MOVE 1 TO DO-BAD
           PERFORM CALL-IT
           ADD 1 TO BAD-ROWS
           IF ST = 0
               ADD 1 TO FAILED
               DISPLAY "FAIL: bad input accepted: " FN-NAME
           END-IF
           MOVE 0 TO DO-BAD.

       FIND-BAD-IX.
           EVALUATE TRUE
           WHEN MODE-NAME = "net" AND F(1)(1:6) = "steady"
               MOVE 1 TO BAD-IX
           WHEN MODE-NAME = "net" AND F(1)(1:3) = "tau"
               MOVE 2 TO BAD-IX
           WHEN MODE-NAME = "net" AND F(1)(1:5) = "exact"
               MOVE 3 TO BAD-IX
           WHEN MODE-NAME = "net"
               MOVE 4 TO BAD-IX
           WHEN MODE-NAME = "iso" AND F(1)(1:5) = "split"
               MOVE 12 TO BAD-IX
           WHEN MODE-NAME = "iso" AND F(1)(1:6) = "demand"
               MOVE 5 TO BAD-IX
           WHEN MODE-NAME = "iso" AND F(1)(1:5) = "exact"
               MOVE 6 TO BAD-IX
           WHEN MODE-NAME = "iso"
               MOVE 7 TO BAD-IX
           WHEN MODE-NAME = "rc1" AND FN-NAME(1:12) = "rc1_simulate"
               MOVE 8 TO BAD-IX
           WHEN MODE-NAME = "rc1"
               MOVE 9 TO BAD-IX
           WHEN MODE-NAME = "rc2"
               MOVE 10 TO BAD-IX
           WHEN OTHER
               MOVE 11 TO BAD-IX
           END-EVALUATE.

      * Column 3: cap|g_out|g|heat|t_out|state|dt. Column 4: expected.
       LOAD-NET.
           MOVE F(3) TO SRC
           PERFORM SPLIT-BARS
           MOVE F(4) TO SRC
           MOVE 8 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(1) TO FN-NAME
           MOVE P-N(1) TO NN.

      * Column 2 building, column 3 step data, column 4 expected.
       LOAD-ISO.
           IF FN-NAME = "split"
               MOVE "iso13790_gain_split" TO FN-NAME
               MOVE F(3) TO SRC
               MOVE 1 TO P-ROW
               PERFORM SPLIT-LIST
               MOVE F(4) TO SRC
               MOVE 3 TO P-ROW
               PERFORM SPLIT-LIST
               EXIT PARAGRAPH
           END-IF
           MOVE F(2) TO SRC
           MOVE 1 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(3) TO SRC
           MOVE 2 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(4) TO SRC
           MOVE 3 TO P-ROW
           PERFORM SPLIT-LIST.

      * Column 2 r;c;dt;t0, column 3 t_out|second, then o, scale, k.
       LOAD-RC1.
           MOVE F(2) TO SRC
           MOVE 1 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(3) TO SRC
           MOVE SPACES TO G-TAB
           UNSTRING SRC DELIMITED BY "|" INTO G(1) G(2)
           END-UNSTRING
           MOVE G(1) TO SRC
           MOVE 2 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE G(2) TO SRC
           MOVE 3 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(4) TO SRC
           MOVE 4 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(5) TO SRC
           MOVE 5 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(6) TO SRC
           MOVE 6 TO P-ROW
           PERFORM SPLIT-LIST.

      * Column 2 variant, 3 net;dt;state, 4 lists, 5 error, 6 o, 7 scale, 8 k.
       LOAD-RC2.
           MOVE F(2) TO VARNT
           MOVE F(3) TO SRC
           MOVE 1 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(4) TO SRC
           MOVE SPACES TO G-TAB
           UNSTRING SRC DELIMITED BY "|" INTO G(1) G(2) G(3)
           END-UNSTRING
           MOVE G(1) TO SRC
           MOVE 2 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE G(2) TO SRC
           MOVE 3 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE G(3) TO SRC
           MOVE 4 TO P-ROW
           PERFORM SPLIT-LIST
           IF F(5)(1:1) NOT = "-"
               MOVE F(5) TO C-ERR
           END-IF
           MOVE F(6) TO SRC
           MOVE 5 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(7) TO SRC
           MOVE 6 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(8) TO SRC
           MOVE 7 TO P-ROW
           PERFORM SPLIT-LIST.

      * Column 2 t_mean;base;k;days, 3 status, then o, k, scale.
       LOAD-HITCHIN.
           IF FN-NAME NOT = "degree_days_hitchin_months"
               MOVE 1 TO SKIP-ROW
               EXIT PARAGRAPH
           END-IF
           MOVE F(2) TO SRC
           MOVE 1 TO P-ROW
           PERFORM SPLIT-LIST
           IF F(3)(1:2) NOT = "ok"
               MOVE F(3) TO C-ERR
           END-IF
           MOVE F(4) TO SRC
           MOVE 2 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(5) TO SRC
           MOVE 3 TO P-ROW
           PERFORM SPLIT-LIST
           MOVE F(6) TO SRC
           MOVE 4 TO P-ROW
           PERFORM SPLIT-LIST.

       CALL-IT.
           MOVE 0 TO ST
           EVALUATE MODE-NAME
           WHEN "net"
               PERFORM CALL-NET
           WHEN "iso"
               PERFORM CALL-ISO
           WHEN "rc1"
               PERFORM CALL-RC1
           WHEN "rc2"
               PERFORM CALL-RC2
           WHEN "hitchin"
               PERFORM CALL-HITCHIN
           END-EVALUATE.

      * Bad input: the first capacity becomes NaN.
       CALL-NET.
           MOVE P-N(1) TO NN
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 1000
               MOVE 0 TO R-VAL(IX)
           END-PERFORM
           IF DO-BAD = 1
               MOVE NAN-V TO P-VAL(1, 1)
           END-IF
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 8
               MOVE P-VAL(1, IX) TO CAP-V(IX)
               MOVE P-VAL(2, IX) TO GO-V(IX)
               MOVE P-VAL(4, IX) TO HEAT-V(IX)
               MOVE P-VAL(6, IX) TO STATE-V(IX)
           END-PERFORM
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 64
               MOVE P-VAL(3, IX) TO GG-V(IX)
           END-PERFORM
           EVALUATE TRUE
           WHEN FN-NAME(1:6) = "steady"
               CALL STATIC "rm_energybasic_rc_network_steady" USING
                   BY VALUE NN
                   BY REFERENCE A-CAP A-GO A-G
                   BY VALUE P-VAL(5, 1)
                   BY REFERENCE A-HEAT R-VAL(1)
                   BY VALUE NULL-PTR
                   RETURNING ST
           WHEN FN-NAME(1:3) = "tau"
               CALL STATIC "rm_energybasic_rc_network_time_constants"
                   USING BY VALUE NN
                   BY REFERENCE A-CAP A-GO A-G
                   R-VAL(1)
                   BY VALUE NULL-PTR
                   RETURNING ST
           WHEN FN-NAME(1:5) = "exact"
               CALL STATIC "rm_energybasic_rc_network_step_exact" USING
                   BY VALUE NN
                   BY REFERENCE A-CAP A-GO A-G
                   BY VALUE P-VAL(7, 1)
                   BY REFERENCE A-STATE
                   BY VALUE P-VAL(5, 1)
                   BY REFERENCE A-HEAT R-VAL(1)
                   BY VALUE NULL-PTR
                   RETURNING ST
           WHEN OTHER
               CALL STATIC "rm_energybasic_rc_network_step_cn" USING
                   BY VALUE NN
                   BY REFERENCE A-CAP A-GO A-G
                   BY VALUE P-VAL(7, 1)
                   BY REFERENCE A-STATE
                   BY VALUE P-VAL(5, 1)
                   BY REFERENCE A-HEAT R-VAL(1)
                   BY VALUE NULL-PTR
                   RETURNING ST
           END-EVALUATE.

      * Bad input: dt is -1.
       CALL-ISO.
           IF FN-NAME(1:19) = "iso13790_gain_split"
               IF DO-BAD = 1
                   MOVE NAN-V TO P-VAL(1, 1)
               END-IF
               CALL STATIC "rm_energybasic_iso13790_gain_split" USING
                   BY VALUE P-VAL(1, 1) P-VAL(1, 2) P-VAL(1, 3)
                   P-VAL(1, 4) P-VAL(1, 5) P-VAL(1, 6) P-VAL(1, 7)
                   BY REFERENCE R-VAL(1)
                   BY VALUE NULL-PTR
                   RETURNING ST
               EXIT PARAGRAPH
           END-IF
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 6
               MOVE P-VAL(1, IX) TO B-VAL(IX)
           END-PERFORM
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 5
               MOVE P-VAL(2, IX + 2) TO I-VAL(IX)
           END-PERFORM
           IF DO-BAD = 1
               COMPUTE P-VAL(2, 1) = -1
           END-IF
           EVALUATE TRUE
           WHEN FN-NAME(1:6) = "demand"
               CALL STATIC "rm_energybasic_iso13790_5r1c_demand_cn"
                   USING BY REFERENCE BLD
                   BY VALUE P-VAL(2, 1) P-VAL(2, 2)
                   BY REFERENCE INP
                   BY VALUE P-VAL(2, 8)
                   BY REFERENCE R-VAL(1)
                   BY VALUE NULL-PTR
                   RETURNING ST
           WHEN FN-NAME(1:5) = "exact"
               CALL STATIC "rm_energybasic_iso13790_5r1c_step_exact"
                   USING BY REFERENCE BLD
                   BY VALUE P-VAL(2, 1) P-VAL(2, 2)
                   BY REFERENCE INP STB
                   BY VALUE NULL-PTR
                   RETURNING ST
           WHEN OTHER
               CALL STATIC "rm_energybasic_iso13790_5r1c_step_cn"
                   USING BY REFERENCE BLD
                   BY VALUE P-VAL(2, 1) P-VAL(2, 2)
                   BY REFERENCE INP STB
                   BY VALUE NULL-PTR
                   RETURNING ST
           END-EVALUATE
           IF FN-NAME(1:6) NOT = "demand"
               PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 4
                   MOVE S-VAL(IX) TO R-VAL(IX)
               END-PERFORM
           END-IF.

      * Bad input: r is NaN.
       CALL-RC1.
           MOVE P-N(2) TO LEN-A
           MOVE P-N(3) TO LEN-B
           MOVE P-N(2) TO LEN-O
           PERFORM COPY-LISTS
           IF DO-BAD = 1
               MOVE NAN-V TO P-VAL(1, 1)
           END-IF
           IF FN-NAME(1:12) = "rc1_simulate"
               CALL STATIC "rm_energybasic_rc1_simulate" USING
                   BY VALUE P-VAL(1, 1) P-VAL(1, 2) P-VAL(1, 3)
                   P-VAL(1, 4)
                   BY REFERENCE L-A
                   BY VALUE LEN-A
                   BY REFERENCE L-B
                   BY VALUE LEN-B
                   BY REFERENCE L-OUT
                   BY VALUE LEN-O NULL-PTR
                   RETURNING ST
           ELSE
               CALL STATIC "rm_energybasic_rc1_heat_for_setpoints" USING
                   BY VALUE P-VAL(1, 1) P-VAL(1, 2) P-VAL(1, 3)
                   P-VAL(1, 4)
                   BY REFERENCE L-A
                   BY VALUE LEN-A
                   BY REFERENCE L-B
                   BY VALUE LEN-B
                   BY REFERENCE L-OUT
                   BY VALUE LEN-O NULL-PTR
                   RETURNING ST
           END-IF.

       COPY-LISTS.
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 1000
               MOVE P-VAL(2, IX) TO LA-V(IX)
               MOVE P-VAL(3, IX) TO LB-V(IX)
               MOVE P-VAL(4, IX) TO LC-V(IX)
           END-PERFORM.

      * Bad input: dt is -1.
       CALL-RC2.
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 5
               MOVE P-VAL(1, IX) TO N-VAL(IX)
           END-PERFORM
           MOVE P-VAL(1, 7) TO T2-VAL(1)
           MOVE P-VAL(1, 8) TO T2-VAL(2)
           MOVE P-N(2) TO LEN-A
           MOVE P-N(3) TO LEN-B
           MOVE P-N(4) TO LEN-C
           MOVE P-N(2) TO LEN-O
           PERFORM COPY-LISTS
           IF DO-BAD = 1
               COMPUTE P-VAL(1, 6) = -1
           END-IF
           CALL STATIC "rm_energybasic_two_node_simulate" USING
               BY REFERENCE NETW
               BY VALUE P-VAL(1, 6)
               BY REFERENCE ST2 L-A
               BY VALUE LEN-A
               BY REFERENCE L-B
               BY VALUE LEN-B
               BY REFERENCE L-C
               BY VALUE LEN-C
               BY REFERENCE L-OUT
               BY VALUE LEN-O NULL-PTR
               RETURNING ST.

      * Bad input: k is 0.
       CALL-HITCHIN.
           MOVE P-VAL(1, 1) TO M-VAL(1)
           MOVE P-VAL(1, 4) TO M-VAL(2)
           MOVE 1 TO NN
           MOVE 0 TO KIND-ARG
           IF DO-BAD = 1
               MOVE 0 TO P-VAL(1, 3)
           END-IF
           CALL STATIC "rm_energybasic_degree_days_hitchin_months"
               USING BY REFERENCE MON
               BY VALUE NN P-VAL(1, 2) P-VAL(1, 3) KIND-ARG
               BY REFERENCE R-VAL(1)
               BY VALUE NULL-PTR
               RETURNING ST.

       CHECK-VALUES.
           EVALUATE MODE-NAME
           WHEN "net"
               PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > P-N(1)
                   MOVE P-VAL(8, IX) TO E-O
                   MOVE R-VAL(IX) TO GOT
                   COMPUTE SCL = FUNCTION MAX(FUNCTION ABS(E-O), 1)
                   COMPUTE TOL = REL-11 * SCL
                   PERFORM COMPARE-ONE
               END-PERFORM
           WHEN "iso"
               IF FN-NAME(1:19) = "iso13790_gain_split"
                   PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 3
                       MOVE P-VAL(3, IX) TO E-O
                       MOVE R-VAL(IX) TO GOT
                       COMPUTE SCL =
                           FUNCTION MAX(FUNCTION ABS(E-O), 1)
                       COMPUTE TOL = REL-12 * SCL
                       PERFORM COMPARE-ONE
                   END-PERFORM
               ELSE
               IF FN-NAME(1:6) = "demand"
                   MOVE P-VAL(3, 1) TO E-O
                   MOVE R-VAL(1) TO GOT
                   COMPUTE SCL = (P-VAL(1, 1) + P-VAL(1, 2)) * 20
                   COMPUTE TOL = REL-12 * SCL
                   PERFORM COMPARE-ONE
               ELSE
                   PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 4
                       MOVE P-VAL(3, IX) TO E-O
                       MOVE R-VAL(IX) TO GOT
                       COMPUTE SCL =
                           FUNCTION MAX(FUNCTION ABS(E-O), 1)
                       COMPUTE TOL = REL-12 * SCL
                       PERFORM COMPARE-ONE
                   END-PERFORM
               END-IF
               END-IF
           WHEN "rc1"
               MOVE P-VAL(4, 1) TO E-O
               MOVE P-VAL(5, 1) TO E-S
               MOVE P-VAL(6, 1) TO E-K
               MOVE LO-V(P-N(2)) TO GOT
               COMPUTE TOL = E-K * EPS * E-S
               PERFORM COMPARE-ONE
           WHEN "rc2"
               MOVE P-VAL(5, 1) TO E-O
               MOVE P-VAL(6, 1) TO E-S
               MOVE P-VAL(7, 1) TO E-K
               IF VARNT = "mass"
                   MOVE 2 TO NODE
               ELSE
                   MOVE 1 TO NODE
               END-IF
               COMPUTE JX = 2 * (P-N(2) - 1) + NODE
               MOVE LO-V(JX) TO GOT
               COMPUTE TOL = E-K * EPS * E-S
               PERFORM COMPARE-ONE
           WHEN "hitchin"
               MOVE P-VAL(2, 1) TO E-O
               MOVE P-VAL(3, 1) TO E-K
               MOVE P-VAL(4, 1) TO E-S
               MOVE R-VAL(1) TO GOT
               COMPUTE TOL = E-K * EPS * E-S
               PERFORM COMPARE-ONE
           END-EVALUATE.

       COMPARE-ONE.
           COMPUTE DIFF = FUNCTION ABS(GOT - E-O)
           IF DIFF > TOL AND GOT NOT = E-O
               ADD 1 TO FAILED
               DISPLAY "FAIL: value " FN-NAME " " IX " " GOT " " E-O
           END-IF.

      * Splits SRC at '|' into G(1..8), then each part into rows 1..8 of P-VAL.
       SPLIT-BARS.
           MOVE SPACES TO G-TAB
           UNSTRING SRC DELIMITED BY "|" INTO
               G(1) G(2) G(3) G(4) G(5) G(6) G(7)
           END-UNSTRING
           PERFORM VARYING JX FROM 1 BY 1 UNTIL JX > 7
               MOVE G(JX) TO SRC
               MOVE JX TO P-ROW
               PERFORM SPLIT-LIST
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
