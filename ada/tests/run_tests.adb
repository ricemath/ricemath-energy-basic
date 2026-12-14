with AUnit.Reporter.Text;
with AUnit.Run;
with Basic_Suite;

procedure Run_Tests is
   procedure Run is new AUnit.Run.Test_Runner (Basic_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Run_Tests;
