      * Given the generated whole-task reference rows, when both heating
      * calls run, then every record field agrees with the reference.
      * Inputs are the cases of tools/oracle/gen_whole_task.py.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RMEBWHOLE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIX ASSIGN TO DYNAMIC FIX-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS FIX-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD FIX.
       01 FIX-REC PIC X(512).
       WORKING-STORAGE SECTION.
       COPY RMEBTYPE.
       01 FIX-PATH PIC X(256).
       01 FIX-STATUS PIC XX.
       01 FN-NAME PIC X(40).
       01 CASE-NAME PIC X(40).
       01 FIELD-NAME PIC X(40).
       01 EXPECT-TEXT PIC X(100).
       01 TAB-CH PIC X VALUE X"09".
       01 EOF-FLAG PIC 9 VALUE 0.
       01 MEANS.
          05 T-MEAN COMP-2 OCCURS 12.
       01 SIGMAS.
          05 SIGMA COMP-2 OCCURS 12.
       01 MEAN-VALUES.
          05 FILLER COMP-2 VALUE 0.5.
          05 FILLER COMP-2 VALUE 1.5.
          05 FILLER COMP-2 VALUE 5.
          05 FILLER COMP-2 VALUE 9.
          05 FILLER COMP-2 VALUE 14.
          05 FILLER COMP-2 VALUE 17.
          05 FILLER COMP-2 VALUE 19.
          05 FILLER COMP-2 VALUE 18.5.
          05 FILLER COMP-2 VALUE 14.5.
          05 FILLER COMP-2 VALUE 9.5.
          05 FILLER COMP-2 VALUE 4.5.
          05 FILLER COMP-2 VALUE 1.5.
       01 BOILER-MEANS REDEFINES MEAN-VALUES.
          05 BOILER-MEAN COMP-2 OCCURS 12.
       01 LEAP-YEAR PIC S9(9) COMP-5.
       01 MONTH-COUNT PIC 9(18) COMP-5 VALUE 12.
       01 SET-TEMP COMP-2 VALUE 20.
       01 GAINS COMP-2.
       01 UA COMP-2.
       01 EFFICIENCY COMP-2.
       01 DD COMP-2 VALUE 2000.
       01 STATUS-CODE PIC S9(9) COMP-5.
       01 NO-DETAIL USAGE POINTER VALUE NULL.
       01 IX BINARY-LONG.
       01 ROWS BINARY-LONG VALUE 0.
       01 FAILED BINARY-LONG VALUE 0.
       01 EXPECTED COMP-2.
       01 ACTUAL COMP-2.
       01 TOL COMP-2.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT FIX-PATH FROM COMMAND-LINE
           OPEN INPUT FIX
           IF FIX-STATUS NOT = "00"
               DISPLAY "whole: cannot open reference file"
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
           PERFORM CHECK-ERRORS
           DISPLAY "whole rows replayed: " ROWS " failed: " FAILED
           IF ROWS NOT = 60 OR FAILED > 0
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "COBOL WHOLE TESTS PASSED"
           END-IF
           STOP RUN.
       ROW.
           IF FIX-REC(1:1) = "#" OR FIX-REC = SPACES
               EXIT PARAGRAPH
           END-IF
           UNSTRING FIX-REC DELIMITED BY TAB-CH INTO
               FN-NAME CASE-NAME FIELD-NAME EXPECT-TEXT
           END-UNSTRING
           EVALUATE FN-NAME
           WHEN "heating_energy_year"
               PERFORM YEAR-CALL
               EVALUATE TRUE
               WHEN FIELD-NAME = "base_temperature"
                   MOVE RM-HY-BASE TO ACTUAL
               WHEN FIELD-NAME = "degree_days_year"
                   MOVE RM-HY-DD-YEAR TO ACTUAL
               WHEN FIELD-NAME(1:12) = "degree_days_"
                   COMPUTE IX = FUNCTION NUMVAL(FIELD-NAME(13:))
                   MOVE RM-HY-DD(IX) TO ACTUAL
               WHEN FIELD-NAME(1:18) = "energy_kwh_months_"
                   COMPUTE IX = FUNCTION NUMVAL(FIELD-NAME(19:))
                   MOVE RM-HY-ENERGY-MONTH(IX) TO ACTUAL
               WHEN FIELD-NAME = "energy_kwh_year"
                   MOVE RM-HY-ENERGY-YEAR TO ACTUAL
               WHEN FIELD-NAME = "heat_kwh_year"
                   MOVE RM-HY-HEAT-YEAR TO ACTUAL
               WHEN FIELD-NAME = "mean_power_w"
                   MOVE RM-HY-MEAN-POWER TO ACTUAL
               WHEN OTHER
                   ADD 1 TO FAILED
               END-EVALUATE
           WHEN "heating_energy_from_degree_days"
               MOVE 200 TO UA
               MOVE 0.8 TO EFFICIENCY
               PERFORM DEGREE-CALL
               EVALUATE FIELD-NAME
               WHEN "heat_kwh" MOVE RM-HD-HEAT TO ACTUAL
               WHEN "energy_kwh" MOVE RM-HD-ENERGY TO ACTUAL
               WHEN OTHER ADD 1 TO FAILED
               END-EVALUATE
           WHEN OTHER
               EXIT PARAGRAPH
           END-EVALUATE
           ADD 1 TO ROWS
           COMPUTE EXPECTED = FUNCTION NUMVAL-F(EXPECT-TEXT)
           COMPUTE TOL = FUNCTION MAX(1, FUNCTION ABS(EXPECTED))
               / (10 ** 11)
           IF STATUS-CODE NOT = 0 OR
               FUNCTION ABS(ACTUAL - EXPECTED) > TOL
               ADD 1 TO FAILED
               DISPLAY "FAIL: " CASE-NAME " " FIELD-NAME
           END-IF.
       YEAR-CALL.
           EVALUATE CASE-NAME
           WHEN "house_boiler"
               MOVE 0 TO LEAP-YEAR
               MOVE 500 TO GAINS
               MOVE 200 TO UA
               MOVE 0.9 TO EFFICIENCY
               PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 12
                   MOVE BOILER-MEAN(IX) TO T-MEAN(IX)
                   MOVE 3 TO SIGMA(IX)
               END-PERFORM
           WHEN "heat_pump_leap"
               MOVE 1 TO LEAP-YEAR
               MOVE 0 TO GAINS
               MOVE 150 TO UA
               MOVE 3 TO EFFICIENCY
               PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 12
                   MOVE 5 TO T-MEAN(IX)
                   MOVE 2 TO SIGMA(IX)
               END-PERFORM
           WHEN OTHER
               ADD 1 TO FAILED
           END-EVALUATE
           PERFORM YEAR-INVOKE.
       YEAR-INVOKE.
           CALL STATIC "rm_energybasic_heating_energy_year" USING
               BY REFERENCE MEANS BY VALUE MONTH-COUNT
               BY REFERENCE SIGMAS BY VALUE MONTH-COUNT LEAP-YEAR
                   SET-TEMP GAINS UA EFFICIENCY
               BY REFERENCE RM-HEATING-YEAR
               BY VALUE NO-DETAIL RETURNING STATUS-CODE.
       DEGREE-CALL.
           CALL STATIC
               "rm_energybasic_heating_energy_from_degree_days" USING
               BY VALUE DD UA EFFICIENCY
               BY REFERENCE RM-HEATING-DEGREE-DAYS
               BY VALUE NO-DETAIL RETURNING STATUS-CODE.
      * Given invalid lengths and efficiencies, both calls return errors.
       CHECK-ERRORS.
           MOVE 11 TO MONTH-COUNT
           PERFORM YEAR-INVOKE
           IF STATUS-CODE = 0 ADD 1 TO FAILED END-IF
           MOVE 12 TO MONTH-COUNT
           MOVE 0 TO EFFICIENCY
           PERFORM YEAR-INVOKE
           IF STATUS-CODE = 0 ADD 1 TO FAILED END-IF
           PERFORM DEGREE-CALL
           IF STATUS-CODE = 0 ADD 1 TO FAILED END-IF
           MOVE 1 TO EFFICIENCY
           MOVE -1 TO DD
           PERFORM DEGREE-CALL
           IF STATUS-CODE = 0 ADD 1 TO FAILED END-IF.
