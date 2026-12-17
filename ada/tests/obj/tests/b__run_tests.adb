pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__run_tests.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__run_tests.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E067 : Short_Integer; pragma Import (Ada, E067, "system__os_lib_E");
   E016 : Short_Integer; pragma Import (Ada, E016, "ada__exceptions_E");
   E012 : Short_Integer; pragma Import (Ada, E012, "system__soft_links_E");
   E010 : Short_Integer; pragma Import (Ada, E010, "system__exception_table_E");
   E007 : Short_Integer; pragma Import (Ada, E007, "ada__containers_E");
   E062 : Short_Integer; pragma Import (Ada, E062, "ada__io_exceptions_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "ada__numerics_E");
   E049 : Short_Integer; pragma Import (Ada, E049, "ada__strings_E");
   E051 : Short_Integer; pragma Import (Ada, E051, "ada__strings__maps_E");
   E054 : Short_Integer; pragma Import (Ada, E054, "ada__strings__maps__constants_E");
   E039 : Short_Integer; pragma Import (Ada, E039, "interfaces__c_E");
   E019 : Short_Integer; pragma Import (Ada, E019, "system__exceptions_E");
   E078 : Short_Integer; pragma Import (Ada, E078, "system__object_reader_E");
   E046 : Short_Integer; pragma Import (Ada, E046, "system__dwarf_lines_E");
   E097 : Short_Integer; pragma Import (Ada, E097, "system__soft_links__initialize_E");
   E034 : Short_Integer; pragma Import (Ada, E034, "system__traceback__symbolic_E");
   E246 : Short_Integer; pragma Import (Ada, E246, "ada__assertions_E");
   E108 : Short_Integer; pragma Import (Ada, E108, "ada__strings__utf_encoding_E");
   E116 : Short_Integer; pragma Import (Ada, E116, "ada__tags_E");
   E106 : Short_Integer; pragma Import (Ada, E106, "ada__strings__text_buffers_E");
   E193 : Short_Integer; pragma Import (Ada, E193, "gnat_E");
   E104 : Short_Integer; pragma Import (Ada, E104, "ada__streams_E");
   E169 : Short_Integer; pragma Import (Ada, E169, "system__file_control_block_E");
   E126 : Short_Integer; pragma Import (Ada, E126, "system__finalization_root_E");
   E102 : Short_Integer; pragma Import (Ada, E102, "ada__finalization_E");
   E168 : Short_Integer; pragma Import (Ada, E168, "system__file_io_E");
   E188 : Short_Integer; pragma Import (Ada, E188, "system__storage_pools_E");
   E186 : Short_Integer; pragma Import (Ada, E186, "system__finalization_masters_E");
   E249 : Short_Integer; pragma Import (Ada, E249, "system__storage_pools__subpools_E");
   E231 : Short_Integer; pragma Import (Ada, E231, "ada__strings__unbounded_E");
   E154 : Short_Integer; pragma Import (Ada, E154, "ada__calendar_E");
   E164 : Short_Integer; pragma Import (Ada, E164, "ada__text_io_E");
   E190 : Short_Integer; pragma Import (Ada, E190, "system__pool_global_E");
   E139 : Short_Integer; pragma Import (Ada, E139, "aunit_E");
   E141 : Short_Integer; pragma Import (Ada, E141, "aunit__memory_E");
   E148 : Short_Integer; pragma Import (Ada, E148, "aunit__memory__utils_E");
   E145 : Short_Integer; pragma Import (Ada, E145, "ada_containers__aunit_lists_E");
   E184 : Short_Integer; pragma Import (Ada, E184, "aunit__tests_E");
   E152 : Short_Integer; pragma Import (Ada, E152, "aunit__time_measure_E");
   E150 : Short_Integer; pragma Import (Ada, E150, "aunit__test_results_E");
   E143 : Short_Integer; pragma Import (Ada, E143, "aunit__assertions_E");
   E199 : Short_Integer; pragma Import (Ada, E199, "aunit__test_filters_E");
   E201 : Short_Integer; pragma Import (Ada, E201, "aunit__simple_test_cases_E");
   E196 : Short_Integer; pragma Import (Ada, E196, "aunit__reporter_E");
   E213 : Short_Integer; pragma Import (Ada, E213, "aunit__reporter__text_E");
   E225 : Short_Integer; pragma Import (Ada, E225, "aunit__test_fixtures_E");
   E223 : Short_Integer; pragma Import (Ada, E223, "aunit__test_caller_E");
   E221 : Short_Integer; pragma Import (Ada, E221, "aunit__test_suites_E");
   E219 : Short_Integer; pragma Import (Ada, E219, "aunit__run_E");
   E242 : Short_Integer; pragma Import (Ada, E242, "ricemath_energy_basic_E");
   E229 : Short_Integer; pragma Import (Ada, E229, "fixture_support_E");
   E257 : Short_Integer; pragma Import (Ada, E257, "ricemath_energy_basic__generic_balance_E");
   E227 : Short_Integer; pragma Import (Ada, E227, "balance_tests_E");
   E270 : Short_Integer; pragma Import (Ada, E270, "ricemath_energy_basic__generic_daily_E");
   E272 : Short_Integer; pragma Import (Ada, E272, "ricemath_energy_basic__generic_fit_E");
   E267 : Short_Integer; pragma Import (Ada, E267, "daily_fit_tests_E");
   E278 : Short_Integer; pragma Import (Ada, E278, "ricemath_energy_basic__generic_infiltration_E");
   E280 : Short_Integer; pragma Import (Ada, E280, "ricemath_energy_basic__generic_monthly_E");
   E275 : Short_Integer; pragma Import (Ada, E275, "infil_monthly_tests_E");
   E286 : Short_Integer; pragma Import (Ada, E286, "ricemath_energy_basic__generic_power_law_E");
   E283 : Short_Integer; pragma Import (Ada, E283, "power_law_tests_E");
   E291 : Short_Integer; pragma Import (Ada, E291, "ricemath_energy_basic__generic_rc1_E");
   E293 : Short_Integer; pragma Import (Ada, E293, "ricemath_energy_basic__generic_rc2_E");
   E289 : Short_Integer; pragma Import (Ada, E289, "rc_tests_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      declare
         procedure F1;
         pragma Import (Ada, F1, "rc_tests__finalize_body");
      begin
         E289 := E289 - 1;
         F1;
      end;
      declare
         procedure F2;
         pragma Import (Ada, F2, "power_law_tests__finalize_body");
      begin
         E283 := E283 - 1;
         F2;
      end;
      declare
         procedure F3;
         pragma Import (Ada, F3, "infil_monthly_tests__finalize_body");
      begin
         E275 := E275 - 1;
         F3;
      end;
      declare
         procedure F4;
         pragma Import (Ada, F4, "daily_fit_tests__finalize_body");
      begin
         E267 := E267 - 1;
         F4;
      end;
      E229 := E229 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "fixture_support__finalize_spec");
      begin
         F5;
      end;
      E221 := E221 - 1;
      declare
         procedure F6;
         pragma Import (Ada, F6, "aunit__test_suites__finalize_spec");
      begin
         F6;
      end;
      E225 := E225 - 1;
      declare
         procedure F7;
         pragma Import (Ada, F7, "aunit__test_fixtures__finalize_spec");
      begin
         F7;
      end;
      E213 := E213 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "aunit__reporter__text__finalize_spec");
      begin
         F8;
      end;
      E199 := E199 - 1;
      E201 := E201 - 1;
      declare
         procedure F9;
         pragma Import (Ada, F9, "aunit__simple_test_cases__finalize_spec");
      begin
         F9;
      end;
      declare
         procedure F10;
         pragma Import (Ada, F10, "aunit__test_filters__finalize_spec");
      begin
         F10;
      end;
      E143 := E143 - 1;
      declare
         procedure F11;
         pragma Import (Ada, F11, "aunit__assertions__finalize_spec");
      begin
         F11;
      end;
      E150 := E150 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "aunit__test_results__finalize_spec");
      begin
         F12;
      end;
      declare
         procedure F13;
         pragma Import (Ada, F13, "aunit__tests__finalize_spec");
      begin
         E184 := E184 - 1;
         F13;
      end;
      E190 := E190 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "system__pool_global__finalize_spec");
      begin
         F14;
      end;
      E164 := E164 - 1;
      declare
         procedure F15;
         pragma Import (Ada, F15, "ada__text_io__finalize_spec");
      begin
         F15;
      end;
      E231 := E231 - 1;
      declare
         procedure F16;
         pragma Import (Ada, F16, "ada__strings__unbounded__finalize_spec");
      begin
         F16;
      end;
      E249 := E249 - 1;
      declare
         procedure F17;
         pragma Import (Ada, F17, "system__storage_pools__subpools__finalize_spec");
      begin
         F17;
      end;
      E186 := E186 - 1;
      declare
         procedure F18;
         pragma Import (Ada, F18, "system__finalization_masters__finalize_spec");
      begin
         F18;
      end;
      declare
         procedure F19;
         pragma Import (Ada, F19, "system__file_io__finalize_body");
      begin
         E168 := E168 - 1;
         F19;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E010 := E010 + 1;
      Ada.Containers'Elab_Spec;
      E007 := E007 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E062 := E062 + 1;
      Ada.Numerics'Elab_Spec;
      E025 := E025 + 1;
      Ada.Strings'Elab_Spec;
      E049 := E049 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E051 := E051 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E054 := E054 + 1;
      Interfaces.C'Elab_Spec;
      E039 := E039 + 1;
      System.Exceptions'Elab_Spec;
      E019 := E019 + 1;
      System.Object_Reader'Elab_Spec;
      E078 := E078 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E046 := E046 + 1;
      System.Os_Lib'Elab_Body;
      E067 := E067 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E097 := E097 + 1;
      E012 := E012 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E034 := E034 + 1;
      E016 := E016 + 1;
      Ada.Assertions'Elab_Spec;
      E246 := E246 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E108 := E108 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E116 := E116 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E106 := E106 + 1;
      Gnat'Elab_Spec;
      E193 := E193 + 1;
      Ada.Streams'Elab_Spec;
      E104 := E104 + 1;
      System.File_Control_Block'Elab_Spec;
      E169 := E169 + 1;
      System.Finalization_Root'Elab_Spec;
      E126 := E126 + 1;
      Ada.Finalization'Elab_Spec;
      E102 := E102 + 1;
      System.File_Io'Elab_Body;
      E168 := E168 + 1;
      System.Storage_Pools'Elab_Spec;
      E188 := E188 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E186 := E186 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E249 := E249 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E231 := E231 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E154 := E154 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E164 := E164 + 1;
      System.Pool_Global'Elab_Spec;
      E190 := E190 + 1;
      E141 := E141 + 1;
      E139 := E139 + 1;
      E148 := E148 + 1;
      E145 := E145 + 1;
      Aunit.Tests'Elab_Spec;
      E184 := E184 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E152 := E152 + 1;
      Aunit.Test_Results'Elab_Spec;
      E150 := E150 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E143 := E143 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E201 := E201 + 1;
      E199 := E199 + 1;
      Aunit.Reporter'Elab_Spec;
      E196 := E196 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E213 := E213 + 1;
      Aunit.Test_Fixtures'Elab_Spec;
      E225 := E225 + 1;
      E223 := E223 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E221 := E221 + 1;
      E219 := E219 + 1;
      E242 := E242 + 1;
      Fixture_Support'Elab_Spec;
      E229 := E229 + 1;
      E257 := E257 + 1;
      E227 := E227 + 1;
      E270 := E270 + 1;
      E272 := E272 + 1;
      Daily_Fit_Tests'Elab_Body;
      E267 := E267 + 1;
      E278 := E278 + 1;
      E280 := E280 + 1;
      Infil_Monthly_Tests'Elab_Body;
      E275 := E275 + 1;
      E286 := E286 + 1;
      Power_Law_Tests'Elab_Body;
      E283 := E283 + 1;
      E291 := E291 + 1;
      E293 := E293 + 1;
      Rc_Tests'Elab_Body;
      E289 := E289 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_run_tests");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/tests/obj/tests/fixture_support.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/tests/obj/tests/balance_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/tests/obj/tests/daily_fit_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/tests/obj/tests/infil_monthly_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/tests/obj/tests/power_law_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/tests/obj/tests/rc_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/tests/obj/tests/run_tests.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/tests/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/tests/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-133376-e39003cfc7654185823902eb002354ae/demand-e92eccfbf26d448d98e988cf18810da8-20261215-093553/work/ada/obj/libdir/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -lm
   --   -ldl
--  END Object file/option list   

end ada_main;
