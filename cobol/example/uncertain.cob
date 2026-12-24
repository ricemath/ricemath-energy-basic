      * Measured inputs and notes: the plain call and the -U entry side by side.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMEBCONS.
       COPY RMEBTYPE.
       COPY RMEBUDAT.
       01 T-MIN COMP-2 VALUE 2.
       01 T-MAX COMP-2 VALUE 10.
       01 T-BASE COMP-2 VALUE 15.5.
       01 PLAIN-DD COMP-2 VALUE 0.
       01 STATUS-CODE PIC S9(9) COMP-5.
       01 NO-DETAIL USAGE POINTER VALUE NULL.
       01 SHOWN PIC -9(4).9(6).
       PROCEDURE DIVISION.
      * 1. The plain call.
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE T-MIN T-MAX T-BASE
               BY REFERENCE PLAIN-DD
               BY VALUE NO-DETAIL
               RETURNING STATUS-CODE
           MOVE PLAIN-DD TO SHOWN
           DISPLAY "plain: " SHOWN
      * 2. The same call with measured inputs: value and std_dev for each.
           MOVE T-MIN TO UNC-V(1)
           MOVE T-MAX TO UNC-V(2)
           MOVE T-BASE TO UNC-V(3)
           MOVE 0.5 TO UNC-S(1)
           MOVE 0.5 TO UNC-S(2)
           MOVE 0.25 TO UNC-S(3)
           PERFORM HDD-MEAN-U
           MOVE UNC-O(1) TO SHOWN
           DISPLAY "value: " SHOWN
           MOVE UNC-OS(1) TO SHOWN
           DISPLAY "std_dev: " SHOWN
           IF UNC-O(1) = PLAIN-DD
               DISPLAY "value equals the plain result"
           END-IF
           MOVE UNC-ON(1) TO UNC-NOTE-IN
           PERFORM NOTE-TEXT-U
           DISPLAY "note kind " UNC-NOTE-KIND ": "
               FUNCTION TRIM(UNC-NOTE-TEXT)
      * 3. A valid input whose two-standard-deviation interval leaves
      *    its range: success, near_limit, and the input position.
           MOVE 1 TO UNC-V(1)
           MOVE 0.99 TO UNC-V(2)
           MOVE 10 TO UNC-V(3)
           MOVE 0 TO UNC-S(1)
           MOVE 0.02 TO UNC-S(2)
           MOVE 0 TO UNC-S(3)
           PERFORM POWER-LAW-FLOW-U
           MOVE UNC-ON(1) TO UNC-NOTE-IN
           PERFORM NOTE-TEXT-U
           DISPLAY "status " UNC-STATUS " note kind " UNC-NOTE-KIND
               " input " UNC-NOTE-INPUT
           DISPLAY FUNCTION TRIM(UNC-NOTE-TEXT)
      * 4. A negative deviation: an error that names std_dev.
           MOVE -1 TO UNC-S(2)
           PERFORM POWER-LAW-FLOW-U
           IF UNC-STATUS NOT = RM-OK
               DISPLAY "error names " RM-DETAIL-FIELD(1:7)
           END-IF
           STOP RUN.

       COPY RMEBUNC.
