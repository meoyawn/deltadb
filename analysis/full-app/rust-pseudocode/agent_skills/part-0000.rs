// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10541178c; symbol: __RNvMNtCswNYa5su7Pa_12agent_skills13global_skillsNtB2_13SkillScanMode12failure_path
// Demangled: <agent_skills::global_skills::SkillScanMode>::failure_path
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCswNYa5su7Pa_12agent_skills13global_skillsNtB2_13SkillScanMode12failure_path(mut a0: *mut u64, mut a1: *mut i64, mut a2: *mut i64) // return-dupe x2
{
  let mut v1: i64; // x23
  let mut v2: i64; // x22
  let mut v3: i64; // x24
  let mut v4: [u8; 16]; // q0 | stack - 0x98 | stack - 0xa0 | stack - 0xb0 | stack - 0xb8 | x0 | x8
  let mut v5: i64; // stack - 0xa0 | x8
  let mut v6: i64; // stack - 0xa0 | stack - 0xb8 | x8
  let mut v7: [u8; 24]; // stack - 0x88
  let mut v8: [u8; 48]; // stack - 0x70
  let mut v9: u64; // x0
  let mut v10: i64; // q0 | x19
  let mut v11: u64; // stack - 0x98 | stack - 0xb0 | x0
  let mut v12: u64; // stack - 0x90 | stack - 0xa8 | x1 | x8
  let mut v13: u64; // stack - 0x98 | x0
  let mut v14: u64; // stack - 0x90 | x1
  
  if *a1 == -1 {
    v10 = a2[1];
    a0[1] = *a2;
    a0[2] = v10;
    a0[3] = a2[2];
    *a0 = 0;
    return;
  }
  v10 = a2[1];
  v2 = a2[2];
  v1 = a1[1];
  v3 = a1[2];
  __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath12strip_prefix(&mut v5,v10,v2,v1,v3);
  if v5 != -2 {
    if v5 != -1 { // branch-flip
      v6 = v5;
      v11 = v13;
      v12 = v14;
    }
    else {
      __RNvXs_NtCsbDOmPPY3Dh7_4path8rel_pathNtB4_7RelPathNtNtCshxvaOLs88l5_5alloc6borrow7ToOwned8to_owned(&mut v6,v13,v14);
    }
    *a0 = 1;
    v4._8_8_ = v11;
    v4._0_8_ = v6;
    *(&mut a0[1] as *mut [u8; 16]) = v4._0_16_;
    a0[3] = v12;
    if *a2 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,*a2,1);
    return;
  }
  __RNCNvMNtCswNYa5su7Pa_12agent_skills13global_skillsNtB4_13SkillScanMode12failure_path0B6_(v7,v10,v2,v1,v3);
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v8);
  v9 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECswNYa5su7Pa_12agent_skills(v7,v8);
  *a0 = 2;
  a0[1] = v9;
  if *a2 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,*a2,1); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1054118d0; symbol: __RNvMNtCswNYa5su7Pa_12agent_skills13global_skillsNtB2_13SkillScanMode6source
// Demangled: <agent_skills::global_skills::SkillScanMode>::source
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCswNYa5su7Pa_12agent_skills13global_skillsNtB2_13SkillScanMode6source(mut a0: *mut i64, mut a1: *mut i64, mut a2: u64, mut a3: u64, mut a4: i64, mut a5: u64)
{
  let mut v1: i64; // stack - 0xc8 | x1 | x8
  let mut v2: i64; // stack - 0x110 | stack - 0xb0 | x20 | x22 | x3
  let mut v3: i64; // d0 | stack - 0x128
  let mut v4: u64; // stack - 0x80
  let mut v5: i64; // d0 | stack - 0xc8 | stack - 0xe0 | x8
  let mut v6: [u8; 24]; // stack - 0x98
  let mut v7: i64; // stack - 0x110 | stack - 0xb0 | x22 | x3
  let mut v8: i64; // d0 | q1 | stack - 0xf8 | x0
  let mut v9: i64; // q0 | stack - 0xf0 | x8
  let mut v10: i64; // q0 | stack - 0x120
  let mut v11: i64; // stack - 0x118 | x8
  let mut v12: u64; // stack - 0x108 | stack - 0xa8 | x21 | x4
  let mut v13: u64; // stack - 0x100 | x1 | x24
  let mut v14: u64; // stack - 0xf8 | x2 | x23
  let mut v15: i64; // q0 | stack - 0xc0 | stack - 0xd8 | x0
  let mut v16: i64; // d1 | stack - 0x100 | stack - 0xb8 | stack - 0xd0 | x1 | x8
  let mut v17: i64; // stack - 0xc0 | x0
  let mut v18: i64; // stack - 0xb8 | x1
  let mut v19: u64; // stack - 0x108 | stack - 0xa8 | x21 | x4
  let mut v20: *mut i64; // stack - 0xa0 | x0 | x1 | x20
  let mut v21: *mut *const (); // stack - 0x78
  let mut v22: *mut i64; // stack - 0x70 | x22
  let mut v23: *mut *const (); // stack - 0x68
  
  if *a1 != -1 { // branch-flip
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath12strip_prefix(&mut v1,a4,a5,a1[1],a1[2]);
    v2 = a4;
    v19 = a5;
    v20 = a1;
    if v1 != -2 {
      if v1 != -1 { // branch-flip
        v5 = v1;
        v15 = v17;
        v16 = v18;
      }
      else {
        __RNvXs_NtCsbDOmPPY3Dh7_4path8rel_pathNtB4_7RelPathNtNtCshxvaOLs88l5_5alloc6borrow7ToOwned8to_owned(&mut v5,v17,v18);
      }
      v8 = a1[3];
      v9 = a1[4];
      *a0 = v5;
      a0[1] = v15;
      a0[2] = v16;
      a0[3] = v8;
      a0[4] = v9;
      return;
    }
    __RNCNvMNtCswNYa5su7Pa_12agent_skills13global_skillsNtB4_13SkillScanMode6source0B6_(v6,&mut v2);
  }
  else {
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath12strip_prefix(&mut v2,a4,a5,a2,a3);
    v7 = a4;
    v12 = a5;
    v13 = a2;
    v14 = a3;
    if v2 != -2 {
      __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&mut v1,v19,v20,0);
      v4 = 0x1098b87d0;
      v21 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
      v23 = __RNvXsb_NtCshxvaOLs88l5_5alloc6borrowINtB5_3CoweENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCswNYa5su7Pa_12agent_skills;
      v22 = &mut v1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v3,0x109358348,&mut v4);
      if 1 <= v1 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v1,1);
      }
      if 1 <= v2 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v2,1);
      }
      *a0 = -0x7fffffffffffffff;
      a0[1] = v3;
      a0[2] = v10;
      a0[3] = v11;
      return;
    }
    __RNCNvMNtCswNYa5su7Pa_12agent_skills13global_skillsNtB4_13SkillScanMode6sources_0B6_(v6,&mut v7);
  }
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v4);
  v8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECswNYa5su7Pa_12agent_skills(v6,&mut v4);
  *a0 = -1;
  a0[1] = v8;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x105411a9c; symbol: __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10invalidate
// Demangled: <agent_skills::global_skills::GlobalSkillsStore>::invalidate
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10invalidate(mut a0: *mut i64, mut a1: *mut u64)
{
  let mut v1: *mut i64; // stack - 0x30 | x0 | x19
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut i64; // stack - 0x30 | x0 | x19
  let mut v4: [u8; 16]; // x1:x0
  let mut v5: u64; // stack - 0x28 | x1
  
  if a0[0x14] == -1 {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_global_skills_generation_overflowedglobal_skills_were_not_installed_with_the_application_filesystemglobal_skills_were_installed_with_a_different_application_filesystema_Display_implementation_returned_an_error_unexpectedlyErrorentity_releasedagent_skills::global_skills::GlobalSkillsStoremid___len_,0x23,0x1098b8818); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  a0[0x14] = a0[0x14] + 1;
  if *a0 == 0 {
    v4 = __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10start_load();
    v5 = SUB168(v4,8);
    v3 = SUB168(v4,0);
    v1 = v3;
    __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtCshxvaOLs88l5_5alloc4sync3ArceEEEENtNtNtB1X_3ops4drop4Drop4dropB2y_(&mut v1);
    if v3 != core::ptr::null_mut__ {
      v2 = *v3;
      *v3 = v2 + -1;
      LORelease();
      if v2 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotIBx_eEEEEE9drop_slowB35_(&mut v1);
      }
    }
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a1,*(&mut a1[1] as *mut u32),*((a1 as i64 + 0xc) as *mut u32));
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x105411b3c; symbol: __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10start_load
// Demangled: <agent_skills::global_skills::GlobalSkillsStore>::start_load
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10start_load(mut a0: *mut i64, mut a1: *mut i64) -> [u8; 16]
{
  let mut v1: *mut *const (); // pc
  let mut v2: [u8; 56]; // stack - 0xf0
  let mut v3: [u8; 16]; // q1 | stack - 0xb8
  let mut v4: i64; // tmp_ldxn | x20 | x8
  let mut v5: *mut i64; // x0 | x21
  let mut v6: *mut i64; // x0 | x8
  let mut v7: i64; // tmp_ldxn | x23 | x8
  let mut v8: [u8; 16]; // q0 | x1:x0
  let mut v9: i64; // d8
  let mut v10: [u8; 16]; // q2 | stack - 0xa8
  let mut v11: [u8; 16]; // q4 | stack - 0x98
  let mut v12: [u8; 16]; // q3 | stack - 0x88
  let mut v13: i64; // d1 | stack - 0x78
  let mut v14: i64; // q1 | stack - 0x70
  let mut v15: i64; // d2 | stack - 0x68
  let mut v16: i64; // q2 | stack - 0x60
  let mut v17: i64; // stack - 0x58 | x8
  
  if a0[0x14] != -1 { // branch-flip
    a0[0x14] = a0[0x14] + 1;
    v9 = a1[1];
    v7 = a1[2];
    if (v7 != -1 && (v4 = *((v7 + 8) as *mut i64), *((v7 + 8) as *mut i64) = v4 + 1, v4 < 0)) {
      v1 = SoftwareBreakpoint(1,0x105411d00) as *mut *const (); // jump-as-call, return-dupe
      return (*v1)();
    }
    v4 = *a1;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v4,0x1098b8800);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x308,8) as *mut i64;
    if v5 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105411ce4 */ panic!("kuna: unstructured goto to label_105411ce4");
    }
    *v5 = v9;
    v8 = *(&mut a1[3] as *mut [u8; 16]);
    *(&mut v5[10] as *mut [u8; 16]) = v12._0_16_;
    v5[0xc] = v13;
    v5[0xd] = v14;
    v5[0xe] = v15;
    v5[0xf] = v16;
    *(&mut v5[2] as *mut [u8; 16]) = v8;
    *(&mut v5[4] as *mut [u8; 16]) = v3._0_16_;
    v5[1] = v7;
    v5[0x10] = v17;
    *(&mut v5[6] as *mut [u8; 16]) = v10._0_16_;
    *(&mut v5[8] as *mut [u8; 16]) = v11._0_16_;
    *(&mut v5[0x60] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v6 != core::ptr::null_mut__ {
      *v6 = v5 as i64;
      v6[1] = 0x1098b8340;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtB1D_4sync3ArceEEEL_EEEB3c_(v2,v4 + 0x298,v6,0x1098b8360,0x1098b8800);
      v8 = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtCshxvaOLs88l5_5alloc4sync3ArceEEEE3newB2y_(v2);
      v5 = SUB168(v8,0);
      if (v5 == core::ptr::null_mut__ || (v7 = *v5, *v5 = v7 + 1, 0 <= v7)) {
        if *a0 != 0 {
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtCshxvaOLs88l5_5alloc4sync3ArceEEEENtNtNtB1X_3ops4drop4Drop4dropB2y_(&mut a0[1]);
          v6 = a0[1] as *mut i64;
          if v6 != core::ptr::null_mut__ {
            v7 = *v6;
            *v6 = v7 + -1;
            LORelease();
            if v7 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotIBx_eEEEEE9drop_slowB35_(&mut a0[1]);
            }
          }
        }
        *a0 = 1;
        a0[1] = v5 as i64;
        a0[2] = -1;
        return v8;
      }
      v1 = SoftwareBreakpoint(1,0x105411d00) as *mut *const ();
      return (*v1)();
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_global_skills_generation_overflowedglobal_skills_were_not_installed_with_the_application_filesystemglobal_skills_were_installed_with_a_different_application_filesystema_Display_implementation_returned_an_error_unexpectedlyErrorentity_releasedagent_skills::global_skills::GlobalSkillsStoremid___len_,0x23,0x1098b8818);
// label_105411ce4:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x308);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  v1 = SoftwareBreakpoint(1,0x105411d00) as *mut *const ();
  return (*v1)();
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x105411d00; symbol: __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore11close_watch
// Demangled: <agent_skills::global_skills::GlobalSkillsStore>::close_watch
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore11close_watch(mut a0: *mut (), mut a1: u64)
{
  let mut v1: u8; // w8
  let mut v2: i64; // stack - 0x68 | x8
  let mut v3: i64; // x1
  let mut v4: u64; // x2
  let mut v5: i64; // x21 | x23
  let mut v6: *mut i64; // x21
  let mut v7: *mut u64; // stack - 0x58 | x22 | x25
  let mut v8: i64; // stack - 0x60 | tmp_ldxn | x0 | x22 | x8
  let mut v9: i64; // stack - 0x60 | x0 | x22
  let mut v10: *mut u64; // stack - 0x58 | x25
  
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECswNYa5su7Pa_12agent_skills(a0 as i64 + 0x80);
  *((a0 as i64 + 0x80) as *mut u8) = 0xff;
  v5 = *((a0 as i64 + 0x60) as *mut i64);
  *((a0 as i64 + 0x60) as *mut u64) = 0;
  if v5 != 0 {
    v7 = (*((a0 as i64 + 0x58) as *mut i64) + 8) as *mut u64;
    loop {
      if v7[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v7,v7[-1],1);
      }
      v7 = &mut v7[3];
      v5 -= 1;
      if !(v5 != 0) {
        break;
      }
    }
  }
  v5 = *((a0 as i64 + 0x78) as *mut i64);
  *((a0 as i64 + 0x78) as *mut u64) = 0;
  if v5 != 0 {
    v6 = (*((a0 as i64 + 0x70) as *mut i64) + 8) as *mut i64;
    loop {
      v1 = *(&mut v6[-1] as *mut u8);
      if 2 <= v1 { // branch-flip
        if v1 != 2 { // branch-flip
          __RNvXs2_NtCshe69um9x0vu_9scheduler8executorINtB5_18RendezvousReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCswNYa5su7Pa_12agent_skills(v6);
          v8 = *(*v6 as *mut i64);
          *(*v6 as *mut i64) = v8 + -1;
          LORelease();
          if v8 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtCshe69um9x0vu_9scheduler8executor15RendezvousStateuEEE9drop_slowCsknDSj2gI8Pz_4gpui(v6);
          }
        }
        else {
          v8 = *v6;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCshe69um9x0vu_9scheduler8executor9TaskStateINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB4_3any3AnyNtNtB4_6marker4SyncNtB2e_4SendEL_EEECswNYa5su7Pa_12agent_skills(v8);
          v3 = 0x18;
          v4 = 8;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,v4); // crossjump-dupe
        }
      }
      else if v1 != 0 {
        v8 = *v6;
        __RNvNtCsjoeLmEi3xZd_10async_task4task12set_canceled(v8);
        __RINvNtCsjoeLmEi3xZd_10async_task4task12set_detacheduECsknDSj2gI8Pz_4gpui(&mut v2,v8);
        if (v2 != 0 && (v7 = v10, v8 = v9, v9 != 0)) {
          if *v10 as *mut *const () != core::ptr::null_mut__ {
            (*(*v10 as *mut *const ()))(v9);
          }
          v3 = v7[1];
          if v3 != 0 {
            v4 = v7[2];
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,v4);
          }
        }
      }
      v6 = &mut v6[2];
      v5 -= 1;
      if !(v5 != 0) {
        break;
      }
    }
  }
  *((a0 as i64 + 0xa8) as *mut u8) = 0;
  __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10invalidate(a0,a1); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x105411e64; symbol: __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore11finish_scan
// Demangled: <agent_skills::global_skills::GlobalSkillsStore>::finish_scan
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore11finish_scan(mut a0: *mut u64, mut a1: *mut i64, mut a2: i64, mut a3: *mut i64) // return-dupe x2
{
  let mut v1: i64; // x21
  let mut v2: [u8; 16]; // q0 | q1 | stack - 0x68 | stack - 0x80 | x1:x0 | x8
  let mut v3: u64; // d0 | stack - 0xa8
  let mut v4: *mut i64; // d0 | q1 | stack - 0x78 | stack - 0x90 | x8
  let mut v5: i64; // stack - 0xc8 | x8
  let mut v6: i64; // stack - 0xc0 | x1
  let mut v7: *mut u64; // x0 | x23 | x25
  let mut v8: i64; // x1 | x23 | x24
  let mut v9: *mut i64; // x8
  let mut v10: *mut u64; // x0 | x19 | x23 | x25
  let mut v11: i64; // x22
  let mut v12: i64; // x24
  let mut v13: i64; // q0 | tmp_ldxn | x27 | x8
  let mut v14: *mut (); // stack - 0xb8 | x22
  let mut v15: u64; // stack - 0xb0 | x21
  let mut v16: u64; // q0 | stack - 0xa0
  let mut v17: u64; // d1 | stack - 0x98
  let mut v18: *mut i64; // d0 | q1 | stack - 0x78 | stack - 0x90
  let mut v19: u64; // stack - 0x88
  let mut v20: u64; // stack - 0x68 | stack - 0x80 | x8
  let mut v21: *mut *const (); // q0 | stack - 0x70 | stack - 0x88
  let mut v22: u64; // stack - 0x68 | stack - 0x80 | x8
  
  if a1[0x14] != a2 {
    *a0 = 0x8000000000000000;
    if *a3 != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCswNYa5su7Pa_12agent_skills13global_skills10SkillsScanEBF_(a3); // tail-call
      return;
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a3[1]); // tail-call
    return;
  }
  if *a3 != -1 {
    v8 = a3[6];
    v1 = a3[7];
    v12 = a3[8];
    v13 = a1[5];
    if v13 != 0 {
      v11 = a1[4];
      loop {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(v11);
        v11 += 0xb8;
        v13 -= 1;
        if !(v13 != 0) {
          break;
        }
      }
    }
    if a1[3] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[4],a1[3] * 0xb8,8);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCswNYa5su7Pa_12agent_skills16SkillLoadFailureENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBH_(&mut a1[6]);
    if a1[6] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[7],a1[6] * 0x68,8);
    }
    v13 = a3[1];
    v2._0_16_ = *(&mut a3[2] as *mut [u8; 16]);
    a1[3] = *a3;
    a1[4] = v13;
    *(&mut a1[5] as *mut [u8; 16]) = v2._0_16_;
    *(&mut a1[7] as *mut [u8; 16]) = *(&mut a3[4] as *mut [u8; 16]);
    a1[9] = a2;
    if *a1 != 0 {
      __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtCshxvaOLs88l5_5alloc4sync3ArceEEEENtNtNtB1X_3ops4drop4Drop4dropB2y_(&mut a1[1]);
      v9 = a1[1] as *mut i64;
      if v9 != core::ptr::null_mut__ {
        v13 = *v9;
        *v9 = v13 + -1;
        LORelease();
        if v13 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotIBx_eEEEEE9drop_slowB35_(&mut a1[1]);
        }
      }
    }
    *a1 = 0;
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCswNYa5su7Pa_12agent_skills5SkillENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v3,&mut a1[3]);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCswNYa5su7Pa_12agent_skills16SkillLoadFailureENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v4,&mut a1[6]);
    v20 = v22;
    v18 = v4;
    v19 = v21 as u64;
    v13 = a1[9];
    *a0 = v3;
    a0[1] = v16;
    a0[2] = v17;
    a0[3] = v4 as u64;
    v2._8_8_ = v22;
    v2._0_8_ = v21 as u64;
    *(&mut a0[4] as *mut [u8; 16]) = v2._0_16_;
    a0[6] = v13;
    if v12 != 0 {
      v10 = (v1 + 8) as *mut u64;
      loop {
        if v10[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v10,v10[-1],1);
        }
        v10 = &mut v10[3];
        v12 -= 1;
        if !(v12 != 0) {
          break;
        }
      }
    }
    if v8 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v8 * 0x18,8);
    return;
  }
  v5 = a3[1];
  v4 = &mut v5;
  v21 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v6,0x1090fb452,&mut v4);
  v2._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v15);
  v8 = SUB168(v2._0_16_,8);
  v7 = SUB168(v2._0_16_,0);
  v10 = v7;
  if v8 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,v7) as *mut u64;
  }
  if v10 != core::ptr::null_mut__ {
    *v10 = 1;
    v10[1] = 1;
    memcpy(&mut v10[2],v14,v15);
    if v6 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v6,1);
    }
    __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore12finish_error(a1);
    a0[1] = v10 as u64;
    a0[2] = v15;
    *a0 = 0x8000000000000002;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v7,v8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x105412134; symbol: __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore12finish_error
// Demangled: <agent_skills::global_skills::GlobalSkillsStore>::finish_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore12finish_error(mut a0: *mut i64)
{
  let mut v1: u8; // w8
  let mut v2: i64; // stack - 0x58 | x8
  let mut v3: i64; // tmp_ldxn | x20 | x22 | x8
  let mut v4: i64; // x1
  let mut v5: u64; // x2
  let mut v6: *mut i64; // x20 | x8
  let mut v7: *mut u64; // stack - 0x48 | x21 | x24
  let mut v8: i64; // stack - 0x50 | tmp_ldxn | x0 | x21 | x8
  let mut v9: i64; // stack - 0x50 | x0 | x21
  let mut v10: *mut u64; // stack - 0x48 | x24
  
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECswNYa5su7Pa_12agent_skills(&mut a0[0x10]);
  *(&mut a0[0x10] as *mut u8) = 0xff;
  v3 = a0[0xc];
  a0[0xc] = 0;
  if v3 != 0 {
    v7 = (a0[0xb] + 8) as *mut u64;
    loop {
      if v7[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v7,v7[-1],1);
      }
      v7 = &mut v7[3];
      v3 -= 1;
      if !(v3 != 0) {
        break;
      }
    }
  }
  v3 = a0[0xf];
  a0[0xf] = 0;
  if v3 != 0 {
    v6 = (a0[0xe] + 8) as *mut i64;
    loop {
      v1 = *(&mut v6[-1] as *mut u8);
      if 2 <= v1 { // branch-flip
        if v1 != 2 { // branch-flip
          __RNvXs2_NtCshe69um9x0vu_9scheduler8executorINtB5_18RendezvousReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCswNYa5su7Pa_12agent_skills(v6);
          v8 = *(*v6 as *mut i64);
          *(*v6 as *mut i64) = v8 + -1;
          LORelease();
          if v8 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtCshe69um9x0vu_9scheduler8executor15RendezvousStateuEEE9drop_slowCsknDSj2gI8Pz_4gpui(v6);
          }
        }
        else {
          v8 = *v6;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCshe69um9x0vu_9scheduler8executor9TaskStateINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB4_3any3AnyNtNtB4_6marker4SyncNtB2e_4SendEL_EEECswNYa5su7Pa_12agent_skills(v8);
          v4 = 0x18;
          v5 = 8;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v4,v5); // crossjump-dupe
        }
      }
      else if v1 != 0 {
        v8 = *v6;
        __RNvNtCsjoeLmEi3xZd_10async_task4task12set_canceled(v8);
        __RINvNtCsjoeLmEi3xZd_10async_task4task12set_detacheduECsknDSj2gI8Pz_4gpui(&mut v2,v8);
        if (v2 != 0 && (v7 = v10, v8 = v9, v9 != 0)) {
          if *v10 as *mut *const () != core::ptr::null_mut__ {
            (*(*v10 as *mut *const ()))(v9);
          }
          v4 = v7[1];
          if v4 != 0 {
            v5 = v7[2];
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v4,v5);
          }
        }
      }
      v6 = &mut v6[2];
      v3 -= 1;
      if !(v3 != 0) {
        break;
      }
    }
  }
  *(&mut a0[0x15] as *mut u8) = 0;
  if *a0 != 0 {
    __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtCshxvaOLs88l5_5alloc4sync3ArceEEEENtNtNtB1X_3ops4drop4Drop4dropB2y_(&mut a0[1]);
    v6 = a0[1] as *mut i64;
    if v6 != core::ptr::null_mut__ {
      v3 = *v6;
      *v6 = v3 + -1;
      LORelease();
      if v3 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotIBx_eEEEEE9drop_slowB35_(&mut a0[1]);
      }
    }
  }
  *a0 = 0;
  if a0[0x14] != -1 {
    a0[0x14] = a0[0x14] + 1;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_global_skills_generation_overflowedglobal_skills_were_not_installed_with_the_application_filesystemglobal_skills_were_installed_with_a_different_application_filesystema_Display_implementation_returned_an_error_unexpectedlyErrorentity_releasedagent_skills::global_skills::GlobalSkillsStoremid___len_,0x23,0x1098b8818); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1054122e8; symbol: __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore23replace_symlink_watches
// Demangled: <agent_skills::global_skills::GlobalSkillsStore>::replace_symlink_watches
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore23replace_symlink_watches(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: *mut i64, mut a3: u8, mut a4: u64)
{
  let mut v1: i64; // stack - 0x80 | stack - 0x88 | x20 | x24
  let mut v2: u64; // stack - 0x70 | x9
  let mut v3: i64; // stack - 0x80 | stack - 0x88 | x20
  let mut v4: u64; // stack - 0x68 | x21 | x4
  let mut v5: i64; // stack - 0x80 | tmp_ldxn | x23 | x25 | x8
  let mut v6: *mut i64; // x8
  let mut v7: *mut i64; // x0 | x22
  let mut v8: u64; // stack - 0x78 | x24
  let mut v9: u64; // x25
  let mut v10: *mut u64; // x26 | x27
  let mut v11: [u8; 16]; // x1:x0
  let mut v12: i64; // stack - 0x80 | stack - 0x88 | x20 | x8
  let mut v13: i64; // stack - 0x78 | x24
  let mut v14: i64; // stack - 0x70 | x4 | x9
  
  v1 = *((a0 as i64 + 0x58) as *mut i64);
  v5 = *((a0 as i64 + 0x60) as *mut i64);
  if v5 != 0 {
    v10 = (v1 + 8) as *mut u64;
    loop {
      if v10[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v10,v10[-1],1);
      }
      v10 = &mut v10[3];
      v5 -= 1;
      if !(v5 != 0) {
        break;
      }
    }
  }
  if *((a0 as i64 + 0x50) as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,*((a0 as i64 + 0x50) as *mut i64) * 0x18,8);
  }
  *((a0 as i64 + 0x50) as *mut [u8; 16]) = *a1;
  *((a0 as i64 + 0x60) as *mut u64) = *(a1[1] as *mut u64);
  *((a0 as i64 + 0xa8) as *mut u8) = a3;
  v1 = a2[1];
  v8 = *a2;
  v14 = v1 + a2[2] * 0x20;
  v3 = v1;
  v12 = v1;
  v13 = v8;
  v4 = a4;
  v11 = __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCsljYkpZbVMBP_8delta_fs7watcher15FsWatchReceiverENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_foldINtNtB8_13in_place_drop11InPlaceDropINtNtCshe69um9x0vu_9scheduler8executor4TaskuEENCINvNtNtB1U_8adapters3map12map_try_foldBX_B3s_B2S_INtNtB1W_6result6ResultB2S_zENCNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5C_17GlobalSkillsStore23replace_symlink_watches0NCINvNtB8_16in_place_collect24write_in_place_with_dropB3s_E0E0B51_EB5E_(&mut v3,v1,v1,&mut v4);
  v2 = v14;
  v5 = v12;
  v3 = 8;
  v12 = 8;
  v13 = 0;
  v14 = 8;
  if v2 - v5 != 0 {
    v9 = ((v2 - v5) as u64) >> 5;
    v7 = (v5 + 0x10) as *mut i64;
    loop {
      v6 = v7[-2] as *mut i64;
      v5 = *v6;
      *v6 = v5 + -1;
      LORelease();
      if v5 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StatebEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v7[-2]);
      }
      __RNvXs2_NtCsljYkpZbVMBP_8delta_fs7watcherNtB5_17SubscriptionLeaseNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v7);
      v5 = *v7;
      if v5 != 0 {
        v10 = v7[1] as *mut u64;
        if *v10 as *mut *const () != core::ptr::null_mut__ {
          (*(*v10 as *mut *const ()))(v5);
        }
        if v10[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v10[1],v10[2]);
        }
      }
      v7 = &mut v7[4];
      v9 -= 1;
      if !(v9 != 0) {
        break;
      }
    }
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCsljYkpZbVMBP_8delta_fs7watcher15FsWatchReceiverENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCswNYa5su7Pa_12agent_skills(&mut v3);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCshe69um9x0vu_9scheduler8executor4TaskuEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCswNYa5su7Pa_12agent_skills(a0 as i64 + 0x68);
  if *((a0 as i64 + 0x68) as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x70) as *mut u64),*((a0 as i64 + 0x68) as *mut i64) << 4,8);
  }
  *((a0 as i64 + 0x68) as *mut i64) = v8 << 1;
  *((a0 as i64 + 0x70) as *mut i64) = v1;
  *((a0 as i64 + 0x78) as *mut u64) = ((SUB168(v11,8) - v1) as u64) >> 4;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1054124a0; symbol: __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore4load
// Demangled: <agent_skills::global_skills::GlobalSkillsStore>::load
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore4load(mut a0: *mut i64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x28 | stack - 0x30 | stack - 0x70 | stack - 0x80 | stack - 0x88 | x8
  let mut v2: u64; // q0 | stack - 0x30 | stack - 0x88
  let mut v3: u64; // d0 | stack - 0x38 | stack - 0x50 | stack - 0x90
  let mut v4: u64; // d0 | stack - 0x50
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: *mut i64; // x0
  let mut v7: u64; // q0 | stack - 0x30 | stack - 0x48 | stack - 0x88
  let mut v8: [u8; 16]; // stack - 0x28 | stack - 0x80 | x8
  let mut v9: i64; // stack - 0x60 | x8
  let mut v10: u64; // q0 | stack - 0x48
  let mut v11: u64; // d0 | stack - 0x38 | stack - 0x90
  let mut v12: u64; // q0 | stack - 0x30 | stack - 0x88
  let mut v13: u64; // stack - 0x28 | stack - 0x80 | x8
  
  if *a0 == 1 {
    v6 = a0[1] as *mut i64;
    if v6 != core::ptr::null_mut__ {
      v5 = *v6;
      *v6 = v5 + 1;
      if v5 < 0 {
        (*(SoftwareBreakpoint(1,0x105412560) as *mut *const ()))(); // jump-as-call
        return;
      }
    }
    return;
  }
  if ((*(&mut a0[0x10] as *mut u8) != 0xff && (*(&mut a0[0x15] as *mut u8) & 1 != 0)) && (a0[9] == a0[0x14])) {
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCswNYa5su7Pa_12agent_skills5SkillENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v4,&mut a0[3]);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCswNYa5su7Pa_12agent_skills16SkillLoadFailureENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v3,&mut a0[6]);
    v2 = v7;
    v13 = v8;
    v11 = v3;
    v12 = v7;
    v9 = a0[9];
    v3 = v4;
    v7 = v10;
    v1._8_8_ = v8;
    v1._0_8_ = v2;
    __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtCshxvaOLs88l5_5alloc4sync3ArceEEEE3newB2y_(&mut v3);
    return;
  }
  __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10start_load(); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1054126e0; symbol: __RNvNtCswNYa5su7Pa_12agent_skills13global_skills19global_skills_store
// Demangled: agent_skills::global_skills::global_skills_store
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCswNYa5su7Pa_12agent_skills13global_skills19global_skills_store(mut a0: *mut u64)
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x70 | x8
  let mut v4: i32; // stack - 0xa8 | w8
  let mut v5: i64; // stack - 0x80 | x0 | x24
  let mut v6: *mut i64; // stack - 0x88 | x0 | x20
  let mut v7: *mut i64; // x0 | x20
  let mut v8: i64; // x8
  let mut v9: i64; // stack - 0x80 | x0 | x24 | x8
  let mut v10: u64; // x9
  let mut v11: i64; // x10
  let mut v12: u64; // x11
  let mut v13: i64; // x13
  let mut v14: u64; // d2 | x21
  let mut v15: [u8; 16]; // q0 | x1:x0
  let mut v16: u32; // stack - 0xa4
  let mut v17: u64; // q0 | stack - 0xa0
  let mut v18: u64; // d1 | stack - 0x98
  let mut v19: u64; // q1 | stack - 0x90
  let mut v20: *mut i64; // stack - 0x78 | x1 | x8
  let mut v21: i64; // stack - 0x68 | x9
  
  v7 = __RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app() as *mut i64;
  v6 = v7;
  v15 = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&mut v7[2],0x1098b82d0);
  v20 = SUB168(v15,8);
  v9 = SUB168(v15,0);
  *((v9 + 0x568) as *mut i64) = *((v9 + 0x568) as *mut i64) + 1;
  v5 = v9;
  if *((v9 + 0x408) as *mut i64) != 0 {
    v8 = 0;
    v10 = *((v9 + 0x3f8) as *mut u64);
    v11 = *((v9 + 0x3f0) as *mut i64);
    v15 = ZEXT816(0x5b5b5b5b5b5b5b5b);
    v12 = v10 & 0xb7178d4fcd276d5b;
    v14 = *((v11 + v12) as *mut u64);
    v1 = CONCAT17(-(((v14 as u64) >> 0x38) as u8 == SUB161(v15,7)),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == SUB161(v15,6)),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == SUB161(v15,5)),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == SUB161(v15,4)),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == SUB161(v15,3)),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == SUB161(v15,2)),CONCAT11(-(((v14 as u64) >> 8) as u8 == SUB161(v15,1)),-(v14 as u8 == SUB161(v15,0))))))))) & 0x8080808080808080;
// label_105412778:
    if v1 != 0 {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x48e872b032d892a5 && *((v13 + -0x20) as *mut i64) == -0x2bac5137414d5c4c {
        v14 = *((v13 + -0x10) as *mut u64);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v14);
        if v21 != -0x48e872b032d892a5 || v3 != -0x2bac5137414d5c4c {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098ba088); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,v14);
        /* kuna: unstructured goto to label_105412820 */ panic!("kuna: unstructured goto to label_105412820");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_105412778 */ panic!("kuna: unstructured goto to label_105412778");
    }
    if NEON_umaxv(CONCAT17(-(((v14 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v14 as u64) >> 8) as u8 == 0xff),-(v14 as u8 == 0xff)))))))),1) & 1 == 0 {
      v8 += 8;
      v12 = v12 + v8 & v10;
      v14 = *((v11 + v12) as *mut u64);
      v1 = CONCAT17(-(((v14 as u64) >> 0x38) as u8 == SUB161(v15,7)),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == SUB161(v15,6)),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == SUB161(v15,5)),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == SUB161(v15,4)),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == SUB161(v15,3)),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == SUB161(v15,2)),CONCAT11(-(((v14 as u64) >> 8) as u8 == SUB161(v15,1)),-(v14 as u8 == SUB161(v15,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_105412778 */ panic!("kuna: unstructured goto to label_105412778");
    }
  }
  v4 = 0;
// label_105412820:
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v9);
  __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&mut v5);
  *v20 = *v20 + 1;
  v9 = *v7;
  *v7 = v9 + -1;
  if v9 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(&mut v6);
  }
  if v4 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v3);
    a0[1] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECswNYa5su7Pa_12agent_skills(_global_skills_were_not_installed_with_the_application_filesystemglobal_skills_were_installed_with_a_different_application_filesystema_Display_implementation_returned_an_error_unexpectedlyErrorentity_releasedagent_skills::global_skills::GlobalSkillsStoremid___len_,0x40,&mut v3);
    *(a0 as *mut u32) = 0;
    return;
  }
  *a0 = CONCAT44(v16,v4);
  a0[1] = v17;
  a0[2] = v18;
  a0[3] = v19;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1054128c8; symbol: __RNvNtCswNYa5su7Pa_12agent_skills13global_skills21install_global_skills
// Demangled: agent_skills::global_skills::install_global_skills
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCswNYa5su7Pa_12agent_skills13global_skills21install_global_skills(mut a0: *mut i64, mut a1: u64, mut a2: *mut ()) // return-dupe
{
  let mut v1: u64; // x12
  let mut v2: u64; // x21
  let mut v3: u64; // tmp
  let mut v4: *mut i64; // stack - 0x180 | stack - 0xc0 | x0 | x20
  let mut v5: [u8; 32]; // stack - 0x170
  let mut v6: u64; // d1 | stack - 0x60
  let mut v7: [u8; 16]; // q1 | ram 0x1090fb2e0 | stack - 0x98 | x0 | x9
  let mut v8: u64; // stack - 0x150 | w2 | x8
  let mut v9: *mut (); // stack - 0xa0 | x19 | x2 | x8
  let mut v10: i64; // tmp_ldxn | x8
  let mut v11: u64; // x9
  let mut v12: i64; // x10
  let mut v13: u64; // x11
  let mut v14: i64; // x13
  let mut v15: [u8; 16]; // d2 | q2 | x1:x0
  let mut v16: u64; // stack - 0x178 | stack - 0xb8 | x1 | x21
  let mut v17: i64; // stack - 0x148 | x0 | x9
  let mut v18: u64; // stack - 0x138
  let mut v19: u64; // stack - 0x130
  let mut v20: u64; // stack - 0x128
  let mut v21: u64; // stack - 0x120
  let mut v22: u64; // stack - 0x118
  let mut v23: u64; // stack - 0x110
  let mut v24: u64; // stack - 0x108
  let mut v25: u64; // stack - 0x100
  let mut v26: u64; // stack - 0xf8
  let mut v27: u64; // stack - 0xf0
  let mut v28: u64; // stack - 0xe8
  let mut v29: u64; // stack - 0xe0
  let mut v30: u64; // stack - 0xd8
  let mut v31: u8; // stack - 0xd0
  let mut v32: *mut i64; // stack - 0x180 | stack - 0xc0 | x0 | x20
  let mut v33: u64; // stack - 0x178 | stack - 0xb8 | x1 | x21
  let mut v34: u64; // stack - 0xb0
  let mut v35: u8; // stack - 0xa8
  let mut v36: u64; // d0 | stack - 0x88
  let mut v37: u64; // d1 | stack - 0x60 | stack - 0x80
  let mut v38: u64; // q1 | stack - 0x58 | stack - 0x78
  let mut v39: [u8; 16]; // q2 | stack - 0x50 | stack - 0x70
  let mut v40: u64; // q1 | stack - 0x58
  let mut v41: [u8; 16]; // q2 | stack - 0x50
  
  v4 = a0;
  v16 = a1;
  if *((a2 as i64 + 0x408) as *mut i64) != 0 {
    v10 = 0;
    v11 = *((a2 as i64 + 0x3f8) as *mut u64);
    v12 = *((a2 as i64 + 0x3f0) as *mut i64);
    v13 = v11 & 0xb7178d4fcd276d5b;
    v15._0_8_ = *((v12 + v13) as *mut u64);
    v15._8_8_ = 0;
    v1 = CONCAT17(-((v15._0_8_ >> 0x38) as u8 == b'['),CONCAT16(-((v15._0_8_ >> 0x30) as u8 == b'['),CONCAT15(-((v15._0_8_ >> 0x28) as u8 == b'['),CONCAT14(-((v15._0_8_ >> 0x20) as u8 == b'['),CONCAT13(-((v15._0_8_ >> 0x18) as u8 == b'['),CONCAT12(-((v15._0_8_ >> 0x10) as u8 == b'['),CONCAT11(-((v15._0_8_ >> 8) as u8 == b'['),-(v15._0_8_ as u8 == b'[')))))))) & 0x8080808080808080;
// label_105412940:
    if v1 != 0 {
      v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v14 = v12 + (v13 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v11) * -0x20;
      if *((v14 + -0x18) as *mut i64) == -0x48e872b032d892a5 && *((v14 + -0x20) as *mut i64) == -0x2bac5137414d5c4c {
        v2 = *((v14 + -0x10) as *mut u64);
        (**((*((v14 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v8,v2);
        if v17 != -0x48e872b032d892a5 || v8 != 0xd453aec8beb2a3b4 { // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098ba088);
        }
        else {
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,v2);
          v15._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 as i64 + 0x28,v8 & 0xffffffff,v8._4_4_);
          if SUB168(v15._0_16_,0) == 0 {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x1090fb300,0x2e,s_1098b82e8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          (**((SUB168(v15._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v9);
          if v7._0_8_ != 0x139e1f958d7cc6f8 || v9 != 0x717f9adc5341a430 as *mut () {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x1090fb300,0x2e,s_1098b82e8);
          }
          if *((SUB168(v15._0_16_,0) + 0x90) as *mut *mut i64) == a0 {
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v8);
            if v17 != -1 {
              v10 = *((v17 + 8) as *mut i64);
              *((v17 + 8) as *mut i64) = v10 + -1;
              LORelease();
              if v10 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
              }
            }
            v10 = *a0;
            *a0 = v10 + -1;
            LORelease();
            if v10 != 1 {
              return;
            }
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDNtCsljYkpZbVMBP_8delta_fs2FsEL_E9drop_slowCswNYa5su7Pa_12agent_skills(&mut v4);
            return;
          }
        }
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_global_skills_were_installed_with_a_different_application_filesystema_Display_implementation_returned_an_error_unexpectedlyErrorentity_releasedagent_skills::global_skills::GlobalSkillsStoremid___len_,0x89,0x1098b8830);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x1090fb300,0x2e,s_1098b82e8);
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_105412940 */ panic!("kuna: unstructured goto to label_105412940");
    }
    if NEON_umaxv(CONCAT17(-(SUB161(v15._0_16_,7) == 0xff),CONCAT16(-(SUB161(v15._0_16_,6) == 0xff),CONCAT15(-(SUB161(v15._0_16_,5) == 0xff),CONCAT14(-(SUB161(v15._0_16_,4) == 0xff),CONCAT13(-(SUB161(v15._0_16_,3) == 0xff),CONCAT12(-(SUB161(v15._0_16_,2) == 0xff),CONCAT11(-(SUB161(v15._0_16_,1) == 0xff),-(SUB161(v15._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
      v10 += 8;
      v13 = v13 + v10 & v11;
      v15._0_8_ = *((v12 + v13) as *mut u64);
      v15._8_8_ = 0;
      v1 = CONCAT17(-((v15._0_8_ >> 0x38) as u8 == b'['),CONCAT16(-((v15._0_8_ >> 0x30) as u8 == b'['),CONCAT15(-((v15._0_8_ >> 0x28) as u8 == b'['),CONCAT14(-((v15._0_8_ >> 0x20) as u8 == b'['),CONCAT13(-((v15._0_8_ >> 0x18) as u8 == b'['),CONCAT12(-((v15._0_8_ >> 0x10) as u8 == b'['),CONCAT11(-((v15._0_8_ >> 8) as u8 == b'['),-(v15._0_8_ as u8 == b'[')))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_105412940 */ panic!("kuna: unstructured goto to label_105412940");
    }
  }
  *((a2 as i64 + 0x568) as *mut i64) = *((a2 as i64 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCswNYa5su7Pa_12agent_skills13global_skills17GlobalSkillsStoreEB1a_(v5,a2 as i64 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,v5);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v7,v5);
  v19 = 8;
  v20 = 0;
  v21 = 0;
  v22 = 8;
  v34 = 0;
  v18 = 0;
  v8 = 0;
  v23 = 0;
  v24 = 0;
  v31 = 0xff;
  v25 = 0;
  v26 = 8;
  v27 = 0;
  v28 = 0;
  v29 = 8;
  v30 = 0;
  v35 = 1;
  v32 = a0;
  v33 = a1;
  v9 = a2;
  if v7._8_8_ != -1 {
    v10 = *((v7._8_8_ + 8) as *mut i64);
    *((v7._8_8_ + 8) as *mut i64) = v10 + -1;
    LORelease();
    if v10 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,0x50,8);
    }
  }
  if *((a2 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
    v36 = *((*((a2 as i64 + 0x140) as *mut i64) + *((a2 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v36 = 0;
  }
  v37 = v6;
  v38 = v40;
  v39._0_16_ = v41._0_16_;
  v7._0_16_ = dat_1090fb2e0;
  v9 = CONCAT44(v9._4_4_,5) as *mut ();
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a2,&mut v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCswNYa5su7Pa_12agent_skills13global_skills17GlobalSkillsStoreEB19_(&mut v9,a2 as i64 + 0x28,v5,&mut v8);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a2);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtNtCswNYa5su7Pa_12agent_skills13global_skills18GlobalSkillsHandleEBU_(a2,&mut v9);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x105412c18; symbol: __RNvNtCswNYa5su7Pa_12agent_skills13global_skills22minimize_watch_targets
// Demangled: agent_skills::global_skills::minimize_watch_targets
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCswNYa5su7Pa_12agent_skills13global_skills22minimize_watch_targets(mut a0: *mut i64, mut a1: *mut i64, mut a2: u64, mut a3: u64)
{
  let mut v1: i64; // stack - 0x1d8 | x21 | x26 | x8 | x9
  let mut v2: i64; // x24
  let mut v3: u64; // x2
  let mut v4: *mut i64; // stack - 0x208 | x22
  let mut v5: i64; // x25
  let mut v6: u64; // x3
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x177 | stack - 0x17f | stack - 0x98 | stack - 0xa0 | stack - 0xff
  let mut v8: [u8; 15]; // d1 | stack - 0x167 | stack - 0x16f | stack - 0x88 | stack - 0x90 | stack - 0xef
  let mut v9: *mut (); // stack - 0x1d0 | x27
  let mut v10: u64; // stack - 0x188 | x21
  let mut v11: *mut (); // stack - 0x1d0 | x27
  let mut v12: *mut (); // stack - 0x190 | x9
  let mut v13: *mut (); // stack - 0x150 | stack - 0x1d0 | x27
  let mut v14: *mut (); // stack - 0x110 | stack - 0x190 | x9
  let mut v15: i64; // d0 | stack - 0x1e8 | x8
  let mut v16: [u8; 17]; // stack - 0x71
  let mut v17: u64; // stack - 0x1c8 | x1 | x19 | x26 | x8
  let mut v18: i64; // x19 | x8
  let mut v19: *mut i64; // stack - 0x208 | x22 | x8
  let mut v20: i64; // stack - 0x1e0 | x26 | x8
  let mut v21: *mut i64; // stack - 0x208 | x20 | x22
  let mut v22: i64; // x21
  let mut v23: i64; // stack - 0x218 | x22 | x8
  let mut v24: i64; // x22 | x23 | x24
  let mut v25: i64; // q0 | stack - 0x1e0 | x8
  let mut v26: i64; // stack - 0x1d8 | x21 | x8 | x9
  let mut v27: u64; // stack - 0x1c8 | x26
  let mut v28: u8; // stack - 0x1c0 | w8
  let mut v29: u64; // d0 | stack - 0x1bf
  let mut v30: u64; // q0 | stack - 0x1b7
  let mut v31: u64; // d1 | stack - 0x1af
  let mut v32: [u8; 7]; // stack - 0x1a7
  let mut v33: u8; // stack - 0x1a0
  let mut v34: [u8; 7]; // stack - 0x19f
  let mut v35: u16; // stack - 0x198 | w10 | w8
  let mut v36: u8; // stack - 0x196 | w9
  let mut v37: u64; // stack - 0x188 | x21
  let mut v38: u8; // stack - 0x180 | w8
  let mut v39: u64; // d0 | stack - 0x17f
  let mut v40: u64; // q0 | stack - 0x177
  let mut v41: u64; // d1 | stack - 0x16f
  let mut v42: [u8; 7]; // stack - 0x167
  let mut v43: u8; // stack - 0x160
  let mut v44: [u8; 7]; // stack - 0x15f
  let mut v45: u16; // stack - 0x158 | w11 | w9
  let mut v46: u8; // stack - 0x156 | w10
  let mut v47: u64; // stack - 0x148 | stack - 0x1c8 | x26
  let mut v48: u8; // stack - 0x140 | stack - 0x1c0 | w8
  let mut v49: u64; // d0 | stack - 0x13f | stack - 0x1bf | stack - 0xd0
  let mut v50: u64; // q0 | stack - 0x137 | stack - 0x1b7 | stack - 0xc8
  let mut v51: u64; // d1 | stack - 0x12f | stack - 0x1af | stack - 0xc0
  let mut v52: [u8; 7]; // stack - 0x127 | stack - 0x1a7 | stack - 0xb8
  let mut v53: u8; // stack - 0x120 | stack - 0x1a0 | stack - 0xb1
  let mut v54: [u8; 7]; // stack - 0x11f | stack - 0x19f | stack - 0xb0
  let mut v55: u16; // stack - 0x118 | stack - 0x198 | w10
  let mut v56: u8; // stack - 0x116 | stack - 0x196 | w9
  let mut v57: u64; // stack - 0x108 | stack - 0x188 | x21
  let mut v58: u8; // stack - 0x100 | stack - 0x180 | w8
  let mut v59: u8; // stack - 0x160 | stack - 0x81 | stack - 0xe0
  let mut v60: [u8; 7]; // stack - 0x15f | stack - 0x80 | stack - 0xdf
  let mut v61: u16; // stack - 0x158 | stack - 0xd8 | w11
  let mut v62: u8; // stack - 0x156 | stack - 0xd6 | w10
  let mut v63: u64; // d0 | stack - 0x1bf | stack - 0xd0
  let mut v64: u64; // q0 | stack - 0x1b7 | stack - 0xc8
  let mut v65: u64; // d1 | stack - 0x1af | stack - 0xc0
  let mut v66: [u8; 7]; // stack - 0x1a7 | stack - 0xb8
  let mut v67: u8; // stack - 0x1a0 | stack - 0xb1
  let mut v68: [u8; 7]; // stack - 0x19f | stack - 0xb0
  let mut v69: u64; // d0 | stack - 0x17f | stack - 0xa0
  let mut v70: u64; // q0 | stack - 0x177 | stack - 0x98
  let mut v71: u64; // d1 | stack - 0x16f | stack - 0x90
  let mut v72: [u8; 7]; // stack - 0x167 | stack - 0x88
  let mut v73: u8; // stack - 0x160 | stack - 0x81
  let mut v74: [u8; 7]; // stack - 0x15f | stack - 0x80
  
  v17 = a1[2];
  if 2 <= v17 {
    v23 = a1[1];
    if 0x15 <= v17 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufNvYBZ_NtNtB8_3cmp10PartialOrd2ltINtNtCshxvaOLs88l5_5alloc3vec3VecBZ_EECswNYa5su7Pa_12agent_skills(v23,v17,v16);
    }
    else {
      v18 = v17 * 0x18 + -0x18;
      v24 = v23;
      loop {
        v24 += 0x18;
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort11insert_tailNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufNvYB18_NtNtBa_3cmp10PartialOrd2ltECswNYa5su7Pa_12agent_skills(v23,v24);
        v18 -= 0x18;
        if !(v18 != 0) {
          break;
        }
      }
    }
  }
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufE8dedup_byNCNvMs4_B5_Bv_5dedup0ECswNYa5su7Pa_12agent_skills(a1);
  v15 = 0;
  v25 = 8;
  v26 = 0;
  v23 = *a1;
  v4 = a1[1] as *mut i64;
  v18 = a1[2];
  v21 = v4; // branch-flip
  if v18 != 0 {
    v19 = v4;
    loop {
      v21 = &mut v19[3];
      v24 = *v19;
      if v24 == -1 {
        /* kuna: unstructured goto to label_105412e68 */ panic!("kuna: unstructured goto to label_105412e68");
      }
      v2 = v19[1];
      v5 = v19[2];
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v11,v2,v5);
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v12,a2,a3);
      v10 = v37;
      v17 = v27;
      v9 = v11;
      if v27 != v37 { // branch-flip
// label_105412d3c:
        if v28 != 0xff {
          v63 = v29;
          v64 = v30;
          v65 = v31;
          v66 = v32;
          v68 = v34;
          v67 = v33;
        }
        v49 = v63;
        v50 = v64;
        v13 = v9;
        v47 = v17;
        v48 = v28;
        v51 = v65;
        v52 = v66;
        v54 = v68;
        v53 = v67;
        v55 = v35;
        v56 = v36;
        if v38 != 0xff {
          v69 = v39;
          v70 = v40;
          v71 = v41;
          v72 = v42;
          v74 = v44;
          v73 = v43;
        }
        v14 = v12;
        v57 = v10;
        v58 = v38;
        v7._8_8_ = v70;
        v7._0_8_ = v69;
        v8._8_7_ = v72;
        v8._0_8_ = v71;
        v60 = v74;
        v59 = v73;
        v61 = v45;
        v62 = v46;
        if (__RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3rev3RevNtNtCs82bWklYMk3w_3std4path10ComponentsENtNtNtBa_6traits8iterator8Iterator5eq_byB3_NCINvYB3_B1v_2eqB3_E0ECswNYa5su7Pa_12agent_skills(&mut v13,&mut v14) & 1 == 0 && (__RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath16is_descendant_of(v2,v5,a2,a3) == 0)) {
          v22 = v26 * 0x18;
          v20 = v25;
          loop {
            v1 = v26;
            if v22 == 0 {
              if v26 == v15 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&mut v15);
              }
              v19 = (v25 + v1 * 0x18) as *mut i64;
              *v19 = v24;
              v19[1] = v2;
              v19[2] = v5;
              v26 = v1 + 1;
              /* kuna: unstructured goto to label_105412cb0 */ panic!("kuna: unstructured goto to label_105412cb0");
            }
            v1 = v20 + 0x18;
            v3 = *((v20 + 8) as *mut u64);
            v6 = *((v20 + 0x10) as *mut u64);
            v22 -= 0x18;
            v20 = v1;
            if !(__RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath16is_descendant_of(v2,v5,v3,v6) & 1 == 0) {
              break;
            }
          }
        }
      }
      else if ((v35 as u8 != v45 as u8 || v35._1_1_ != 0x2) || v45._1_1_ != 0x2 || (memcmp(v11,v12,v27) != 0)) {
        /* kuna: unstructured goto to label_105412d3c */ panic!("kuna: unstructured goto to label_105412d3c");
      }
      if v24 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v24,1);
      }
// label_105412cb0:
      v19 = v21;
      if !(v21 != &mut v4[v18 * 3]) {
        break;
      }
    }
  }
  else {
// label_105412e68:
    v17 = &mut v4[v18 * 3] as i64 - v21 as i64;
    if v17 != 0 {
      v17 /= 0x18;
      v21 = &mut v21[1];
      loop {
        if v21[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v21,v21[-1],1);
        }
        v21 = &mut v21[3];
        v17 -= 1;
        if !(v17 != 0) {
          break;
        }
      }
    }
  }
  if v23 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v23 * 0x18,8);
  }
  *a0 = v15;
  a0[1] = v25;
  a0[2] = v26;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x105412f48; symbol: __RNvNtCswNYa5su7Pa_12agent_skills13global_skills23enqueue_skill_directory
// Demangled: agent_skills::global_skills::enqueue_skill_directory
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCswNYa5su7Pa_12agent_skills13global_skills23enqueue_skill_directory(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: u64, mut a3: *mut u64, mut a4: *mut i64)
{
  let mut v1: u64; // x9
  let mut v2: *mut (); // x0 | x21
  let mut v3: *mut i64; // x24 | x25 | x4
  let mut v4: *mut u64; // x8
  let mut v5: u64; // q0 | stack - 0x58 | x8
  let mut v6: *mut u64; // x8
  let mut v7: u64; // x9
  let mut v8: u64; // x20 | x8
  let mut v9: *mut (); // x22
  let mut v10: i64; // x22
  let mut v11: u64; // d1 | stack - 0x70 | x23 | x8
  let mut v12: u64; // d0 | stack - 0x80
  let mut v13: u64; // q0 | stack - 0x78
  let mut v14: [u8; 16]; // q0 | stack - 0x68 | x1:x0
  let mut v15: u64; // q1 | stack - 0x68
  let mut v16: u64; // d0 | stack - 0x60
  
  if a2 & 1 != 0 {
    v8 = *(a1[1] as *mut u64);
    v3 = a4;
    if 0 <= (v8 as i64) {
      /* kuna: unstructured goto to label_105412f84 */ panic!("kuna: unstructured goto to label_105412f84");
    }
    v11 = 0;
    loop {
      v14 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,v8);
      a1 = SUB168(v14,8);
      a0 = SUB168(v14,0);
      v3 = a4;
// label_105412f84:
      if v8 == 0 {
        v2 = 0x1 as *mut ();
        v10 = v3[2];
        if v10 != *v3 {
          /* kuna: unstructured goto to label_105412ffc */ panic!("kuna: unstructured goto to label_105412ffc");
        }
        /* kuna: unstructured goto to label_105412fdc */ panic!("kuna: unstructured goto to label_105412fdc");
      }
      v9 = *((*a1 as i64 + 8) as *mut *mut ());
      a4 = v3;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1) as *mut ();
      if !(v2 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v2,v9,v8);
    v10 = v3[2];
    if v10 == *v3 {
// label_105412fdc:
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(v3);
    }
// label_105412ffc:
    v4 = (v3[1] + v10 * 0x18) as *mut u64;
    *v4 = v8;
    v4[1] = v2 as u64;
    v4[2] = v8;
    v3[2] = v10 + 1;
  }
  v12 = *a0;
  v13 = a0[1];
  v11 = a0[2];
  v14 = *a1;
  v5 = *(a1[1] as *mut u64);
  v8 = a3[3];
  v7 = *a3;
  if v8 == v7 {
    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeTNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufB16_EE4growCswNYa5su7Pa_12agent_skills(a3);
    v8 = a3[3];
    v7 = *a3;
  }
  a3[3] = v8 + 1;
  v1 = 0;
  if v7 <= a3[2] + v8 {
    v1 = v7;
  }
  v6 = (a3[1] + ((a3[2] + v8) - v1) * 0x30) as *mut u64;
  v15 = SUB168(v14,0);
  *v6 = v12;
  v6[1] = v13;
  v6[2] = v11;
  v6[3] = v15;
  v16 = SUB168(v14,8);
  v6[4] = v16;
  v6[5] = v5;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1054130c0; symbol: __RNvNtCswNYa5su7Pa_12agent_skills13global_skills23global_skills_directory
// Demangled: agent_skills::global_skills::global_skills_directory
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCswNYa5su7Pa_12agent_skills13global_skills23global_skills_directory(mut a0: *mut i64)
{
  let mut v1: i64; // stack - 0x80 | x20
  let mut v2: u64; // stack - 0x78 | x21
  let mut v3: u64; // stack - 0x70 | x22
  let mut v4: i64; // stack - 0x50 | stack - 0x80 | x20 | x8
  let mut v5: i64; // d0 | stack - 0x68 | x8
  let mut v6: i64; // d0 | stack - 0x50 | stack - 0x80 | x1 | x8
  let mut v7: u64; // stack - 0x78 | x21
  let mut v8: u64; // stack - 0x70 | x22 | x8
  let mut v9: i64; // q0 | stack - 0x48 | stack - 0x60 | x8
  let mut v10: i64; // stack - 0x58 | x8
  let mut v11: u64; // q0 | stack - 0x48 | stack - 0x78 | x22
  let mut v12: u64; // stack - 0x40 | stack - 0x70 | x1 | x8
  
  __RNvCs1aoB3gXmycE_4dirs8home_dir(&mut v4);
  v1 = v4;
  if v4 != -1 {
    v3 = v8;
    v2 = v7;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v5,v7,v8);
    if v5 != 0 { // branch-flip
      v6 = v4;
      v11 = v7;
      v12 = v8;
      if v4 != -1 {
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v6,v2,v3,0x1090fb3d0,7);
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v5,v11,v12,0x1090fb3d7,6);
        if v6 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v6,1);
        }
        if v1 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
        }
        *a0 = v5;
        a0[1] = v9;
        a0[2] = v10;
        return;
      }
    }
    else {
      v6 = -1;
      if v1 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
      }
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6 as u64 | 8);
  }
  *a0 = -1;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1054131f0; symbol: __RNvNtCswNYa5su7Pa_12agent_skills13global_skills23global_skills_installed
// Demangled: agent_skills::global_skills::global_skills_installed
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCswNYa5su7Pa_12agent_skills13global_skills23global_skills_installed() -> u64
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // stack - 0x50 | x0 | x22
  let mut v5: *mut i64; // stack - 0x58 | x0 | x19
  let mut v6: *mut i64; // x0 | x19
  let mut v7: i64; // x8
  let mut v8: i64; // stack - 0x50 | x0 | x22 | x8
  let mut v9: u64; // x9
  let mut v10: i64; // x10
  let mut v11: u64; // x11
  let mut v12: i64; // x13
  let mut v13: u64; // d2 | x20
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: *mut i64; // stack - 0x48 | x1 | x8
  let mut v16: i64; // stack - 0x38 | x9
  
  v6 = __RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app() as *mut i64;
  v5 = v6;
  v14 = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&mut v6[2],0x1098b82d0);
  v15 = SUB168(v14,8);
  v8 = SUB168(v14,0);
  *((v8 + 0x568) as *mut i64) = *((v8 + 0x568) as *mut i64) + 1;
  v4 = v8;
  if *((v8 + 0x408) as *mut i64) != 0 {
    v7 = 0;
    v9 = *((v8 + 0x3f8) as *mut u64);
    v10 = *((v8 + 0x3f0) as *mut i64);
    v11 = v9 & 0xb7178d4fcd276d5b;
    v13 = *((v10 + v11) as *mut u64);
    v1 = CONCAT17(-(((v13 as u64) >> 0x38) as u8 == b'['),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == b'['),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == b'['),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == b'['),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == b'['),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == b'['),CONCAT11(-(((v13 as u64) >> 8) as u8 == b'['),-(v13 as u8 == b'[')))))))) & 0x8080808080808080;
// label_105413280:
    if v1 != 0 {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v12 = v10 + (v11 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v9) * -0x20;
      if *((v12 + -0x18) as *mut i64) == -0x48e872b032d892a5 && *((v12 + -0x20) as *mut i64) == -0x2bac5137414d5c4c {
        (**((*((v12 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,*((v12 + -0x10) as *mut u64));
        if v16 != -0x48e872b032d892a5 || v3 != -0x2bac5137414d5c4c {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098ba088); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v13 = 1;
        /* kuna: unstructured goto to label_10541331c */ panic!("kuna: unstructured goto to label_10541331c");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_105413280 */ panic!("kuna: unstructured goto to label_105413280");
    }
    if NEON_umaxv(CONCAT17(-(((v13 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v13 as u64) >> 8) as u8 == 0xff),-(v13 as u8 == 0xff)))))))),1) & 1 == 0 {
      v7 += 8;
      v11 = v11 + v7 & v9;
      v13 = *((v10 + v11) as *mut u64);
      v1 = CONCAT17(-(((v13 as u64) >> 0x38) as u8 == b'['),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == b'['),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == b'['),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == b'['),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == b'['),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == b'['),CONCAT11(-(((v13 as u64) >> 8) as u8 == b'['),-(v13 as u8 == b'[')))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_105413280 */ panic!("kuna: unstructured goto to label_105413280");
    }
  }
  v13 = 0;
// label_10541331c:
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v8);
  __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&mut v4);
  *v15 = *v15 + 1;
  v8 = *v6;
  *v6 = v8 + -1;
  if v8 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(&mut v5);
    return v13;
  }
  return v13;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10541338c; symbol: __RNvNtCswNYa5su7Pa_12agent_skills13global_skills27finish_failed_global_skills
// Demangled: agent_skills::global_skills::finish_failed_global_skills
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCswNYa5su7Pa_12agent_skills13global_skills27finish_failed_global_skills(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: u64)
{
  let mut v1: u64; // stack - 0x60 | w8 | w9 | x8
  let mut v2: u8; // stack - 0x62
  let mut v3: i32; // stack - 0x60 | stack - 0xa0 | w8
  let mut v4: u8; // stack - 0x61 | w8
  let mut v5: u64; // stack - 0x78 | x0
  let mut v6: *mut i64; // stack - 0x80 | x0 | x21
  let mut v7: u64; // stack - 0xa8 | x1 | x20
  let mut v8: *mut i64; // x0 | x21
  let mut v9: u64; // x0
  let mut v10: i64; // tmp_ldxn | x8
  let mut v11: [u8; 16]; // x1:x0
  let mut v12: u32; // stack - 0x5c | stack - 0x9c | w9
  let mut v13: i64; // stack - 0x98 | x0
  let mut v14: *mut i64; // stack - 0x70 | x1 | x8
  let mut v15: *mut i32; // stack - 0x58 | x10 | x9
  let mut v16: *mut u8; // stack - 0x50 | x8
  
  v7 = a2;
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v1);
  if v1 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v1);
    v9 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECswNYa5su7Pa_12agent_skills(0x1090fb37f,0xf,&mut v1);
    *a0 = 0xffffffffffffffff;
    a0[1] = v9;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v7);
    return;
  }
  v3 = v1 as i32;
  v12 = v1._4_4_;
  v13 = v15 as i64;
  v8 = __RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app(a3) as *mut i64;
  v6 = v8;
  v11 = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&mut v8[2],0x1098b8380);
  v14 = SUB168(v11,8);
  v5 = SUB168(v11,0);
  v2 = 1;
  v4 = 0;
  v1 = &mut v2;
  v15 = &mut v3;
  v16 = &mut v4;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v5,&mut v3,0x1090fb300,0x2e,&mut v1,0x1098b8568);
  if v4 & 1 != 0 {
    __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&mut v5);
    *v14 = *v14 + 1;
    v10 = *v8;
    *v8 = v10 + -1;
    if v10 + -1 == 0 {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(&mut v6);
    }
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
    if v13 != -1 {
      v10 = *((v13 + 8) as *mut i64);
      *((v13 + 8) as *mut i64) = v10 + -1;
      LORelease();
      if v10 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8);
      }
    }
    *a0 = 0xffffffffffffffff;
    a0[1] = a2;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098b83c0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x105413514; symbol: __RNvNtCswNYa5su7Pa_12agent_skills13global_skills28finish_missing_global_skills
// Demangled: agent_skills::global_skills::finish_missing_global_skills
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCswNYa5su7Pa_12agent_skills13global_skills28finish_missing_global_skills(mut a0: *mut i64, mut a1: u64, mut a2: u64) // return-dupe x2
{
  let mut v1: i32; // stack - 0x68 | stack - 0xe0 | w8
  let mut v2: u64; // stack - 0x68 | w8 | w9 | x22
  let mut v3: u8; // stack - 0x69
  let mut v4: *mut u8; // d0 | stack - 0x60 | stack - 0xc0 | x8
  let mut v5: u64; // stack - 0x80 | x0
  let mut v6: *mut i64; // stack - 0x88 | x0 | x20
  let mut v7: i64; // stack - 0x68 | tmp_ldxn | x0 | x22 | x8
  let mut v8: *mut i64; // x0 | x20
  let mut v9: i64; // x8
  let mut v10: [u8; 16]; // x1:x0
  let mut v11: u32; // stack - 0x64 | stack - 0xdc | w9
  let mut v12: *mut u8; // stack - 0x60 | stack - 0xd8 | x0 | x10
  let mut v13: *mut u8; // q0 | sp | stack - 0xb8
  let mut v14: [u8; 16]; // q1 | stack - 0x48 | stack - 0x50 | stack - 0xb0
  let mut v15: [u8; 16]; // q0 | stack - 0x40 | stack - 0xa0
  let mut v16: *mut i64; // stack - 0x78 | x1 | x8
  let mut v17: *mut u8; // d0 | stack - 0x60 | x10
  let mut v18: i64; // q0 | stack - 0x58
  let mut v19: u64; // stack - 0x50
  let mut v20: u64; // stack - 0x48
  let mut v21: [u8; 16]; // q0 | stack - 0x40
  
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v2);
  if v2 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v2);
    v7 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECswNYa5su7Pa_12agent_skills(0x1090fb37f,0xf,&mut v2);
    *a0 = -1;
    a0[1] = v7;
    return;
  }
  v1 = v2 as i32;
  v11 = v2._4_4_;
  v12 = v17;
  v8 = __RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app(a2) as *mut i64;
  v6 = v8;
  v10 = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&mut v8[2],0x1098b8380);
  v16 = SUB168(v10,8);
  v5 = SUB168(v10,0);
  v3 = 1;
  v2 = -1;
  v4 = &mut v3;
  v14._0_8_ = &mut v2 as u64;
  v13 = &mut v1;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v5,&mut v1,0x1090fb300,0x2e,&mut v4,0x1098b8478);
  v7 = v2;
  if v2 == -1 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098b83c0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v14._8_8_ = v20;
  v14._0_8_ = v19;
  v4 = v17;
  v13 = v18 as *mut i32;
  v15._0_16_ = v21._0_16_;
  __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&mut v5);
  *v16 = *v16 + 1;
  v9 = *v8;
  *v8 = v9 + -1;
  if v9 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(&mut v6);
  }
  *a0 = v7;
  a0[1] = v4 as i64;
  a0[2] = v13 as i64;
  *(&mut a0[3] as *mut [u8; 16]) = v14._0_16_;
  *(&mut a0[5] as *mut [u8; 16]) = v15._0_16_;
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v1);
  if v12 == 0xffffffffffffffff as *mut u8 {
    return;
  }
  v7 = *(&mut v12[8] as *mut i64);
  *(&mut v12[8] as *mut i64) = v7 + -1;
  LORelease();
  if v7 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x50,8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542c748; symbol: __RNvCswNYa5su7Pa_12agent_skills10escape_xml
// Demangled: agent_skills::escape_xml
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills10escape_xml(mut a0: *mut i64, mut a1: *mut u8, mut a2: i64)
{
  let mut v1: u64; // x9
  let mut v2: u64; // x2 | x9
  let mut v3: u32; // w11
  let mut v4: u8; // tmp
  let mut v5: u8; // w11
  let mut v6: i64; // d0 | stack - 0x78 | x10 | x9
  let mut v7: *mut u8; // stack - 0x80 | x0 | x10
  let mut v8: i64; // stack - 0x68 | stack - 0x88 | x1
  let mut v9: i64; // stack - 0x70 | x9
  let mut v10: *mut u8; // stack - 0x80 | x0 | x10
  let mut v11: u32; // w11 | w26
  let mut v12: i64; // q0 | stack - 0x70 | x9
  let mut v13: i64; // stack - 0x68 | x1 | x9
  
  v6 = 0;
  v12 = 1;
  v13 = 0;
  if a2 != 0 {
    v8 = 0;
    v9 = 1;
    v7 = a1;
    loop {
      v10 = &mut v7[1];
      v11 = *v7 as u32;
      if b'\0' <= (*v7 as u8) { // branch-flip
        if 0x27 <= v11 {
          /* kuna: unstructured goto to label_10542c868 */ panic!("kuna: unstructured goto to label_10542c868");
        }
// label_10542c8d0:
        if v11 == 0x22 {
          if ((v6 - v8) as u64) < 6 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,6,1,1);
            v8 = v13;
            v9 = v12;
          }
          *(&mut ((v9 + v8) as *mut u32)[1] as *mut u16) = 0x3b74;
          *((v9 + v8) as *mut u32) = 0x6f757126;
          /* kuna: unstructured goto to label_10542c7dc */ panic!("kuna: unstructured goto to label_10542c7dc");
        }
        if v11 != 0x26 {
          /* kuna: unstructured goto to label_10542c928 */ panic!("kuna: unstructured goto to label_10542c928");
        }
        if ((v6 - v8) as u64) < 5 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,5,1,1);
          v8 = v13;
        }
        *((v12 + v8) as *mut u32) = 0x706d6126;
        *(&mut ((v12 + v8) as *mut u32)[1] as *mut u8) = 0x3b;
        v8 += 5;
        v9 = v12;
      }
      else {
        if 0xe0 <= v11 { // branch-flip
          v3 = v7[2] & 0x3f | (v7[1] & 0x3f) << 6;
          if 0xf0 <= v11 { // branch-flip
            v10 = &mut v7[4];
            v11 = v7[3] & 0x3f | v3 << 6 | (v11 & 7) << 0x12;
          }
          else {
            v10 = &mut v7[3];
            v11 = v3 | (v11 & 0x1f) << 0xc;
          }
        }
        else {
          v10 = &mut v7[2];
          v11 = v7[1] & 0x3f | (v11 & 0x1f) << 6;
        }
        if v11 <= 0x26 {
          /* kuna: unstructured goto to label_10542c8d0 */ panic!("kuna: unstructured goto to label_10542c8d0");
        }
// label_10542c868:
        if v11 != 0x27 { // branch-flip
          if v11 != 0x3c { // branch-flip
            if v11 != 0x3e { // branch-flip
// label_10542c928:
              if 0x80 <= v11 { // branch-flip
                v1 = 3;
                if 0x10000 <= v11 {
                  v1 = 4;
                }
                v2 = 2;
                if 0x800 <= v11 {
                  v2 = v1;
                }
                if ((v6 - v8) as u64) < v2 {
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,v2,1,1);
                }
                v5 = v11 as u8 & 0x3f | 0x80;
                v7 = (v12 + v8) as *mut u8;
                v9 = v12;
                if 0x800 <= v11 { // branch-flip
                  v4 = (v11 >> 6) as u8 & 0x3f | 0x80;
                  if v11 >> 0x10 != 0 { // branch-flip
                    *v7 = (v11 >> 0x12) as u8 | 0xf0;
                    v7[1] = (v11 >> 0xc) as u8 & 0x3f | 0x80;
                    v7[2] = v4;
                    v7[3] = v5;
                    v8 += 4;
                  }
                  else {
                    *v7 = (v11 >> 0xc) as u8 | 0xe0;
                    v7[1] = v4;
                    v7[2] = v5;
                    v8 += 3;
                  }
                }
                else {
                  *v7 = (v11 >> 6) as u8 | 0xc0;
                  v7[1] = v5;
                  v8 += 2;
                }
              }
              else {
                if v6 == v8 {
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,1,1,1);
                }
                *((v12 + v8) as *mut u8) = v11 as u8;
                v8 += 1;
                v9 = v12;
              }
            }
            else {
              if ((v6 - v8) as u64) < 4 {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,4,1,1);
                v8 = v13;
                v9 = v12;
              }
              *((v9 + v8) as *mut u32) = 0x3b746726;
              v8 += 4;
            }
          }
          else {
            if ((v6 - v8) as u64) < 4 {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,4,1,1);
              v8 = v13;
            }
            *((v12 + v8) as *mut u32) = 0x3b746c26;
            v8 += 4;
            v9 = v12;
          }
        }
        else {
          if ((v6 - v8) as u64) < 6 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,6,1,1);
            v8 = v13;
            v9 = v12;
          }
          *(&mut ((v9 + v8) as *mut u32)[1] as *mut u16) = 0x3b73;
          *((v9 + v8) as *mut u32) = 0x6f706126;
// label_10542c7dc:
          v8 += 6;
        }
      }
      v7 = v10;
      v13 = v8;
      if !(v10 != &mut a1[a2]) {
        break;
      }
    }
  }
  *a0 = v6;
  a0[1] = v12;
  a0[2] = v13;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542cb88; symbol: __RNvCswNYa5su7Pa_12agent_skills11parse_skill
// Demangled: agent_skills::parse_skill
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills11parse_skill(mut a0: *mut i64, mut a1: *mut u8, mut a2: *mut u8, mut a3: *mut u64) // return-dupe x4
{
  let mut v1: u8; // w11
  let mut v2: bool; // tmpzr | zr
  let mut v3: i64; // stack - 0x1e0 | x1 | x26 | x8 | x9
  let mut v4: bool; // tmpzr | zr
  let mut v5: [u8; 16]; // q1 | x1:x0
  let mut v6: [u8; 16]; // q0 | stack - 0x98 | stack - 0xa0
  let mut v7: u8; // stack - 0x168 | w23
  let mut v8: u8; // stack - 0x167 | w21
  let mut v9: u32; // stack - 0x160 | w8
  let mut v10: u64; // q0 | stack - 0x130 | stack - 0x1b0
  let mut v11: i64; // d0 | stack - 0x1e0 | stack - 0x90 | x1 | x26
  let mut v12: bool; // tmpzr | w8 | zr
  let mut v13: i64; // q0 | x1
  let mut v14: i64; // stack - 0x208 | x10 | x8 | x9
  let mut v15: u64; // x1 | x27 | x8
  let mut v16: i64; // x8
  let mut v17: *mut u8; // q0 | stack - 0x150 | stack - 0x158 | stack - 0x1d0 | stack - 0xc8 | x19 | x25 | x27 | x9
  let mut v18: i64; // x1 | x9
  let mut v19: *mut u8; // stack - 0x150 | x10 | x11 | x19 | x23 | x25 | x27 | x9
  let mut v20: *mut u8; // d0 | stack - 0x158 | stack - 0x1d8 | stack - 0xd0 | stack - 0xd8 | x0 | x10 | x11 | x19 | x22 | x23 | x26 | x8 | x9
  let mut v21: *mut u8; // d0 | stack - 0x158 | stack - 0x1d8 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | x0 | x10 | x11 | x22 | x23 | x24 | x9
  let mut v22: bool; // w26
  let mut v23: *mut u8; // stack - 0xd8 | x11 | x22 | x23 | x25 | x27 | x28 | x9
  let mut v24: u64; // d1
  let mut v25: u64; // q1
  let mut v26: *mut u8; // stack - 0x1f0 | x2 | x25 | x27 | x8
  let mut v27: *mut u8; // stack - 0x1e8 | x25 | x27 | x28 | x3 | x9
  let mut v28: [u8; 16]; // q0 | stack - 0x1d8 | stack - 0x80 | stack - 0x88 | stack - 0xd0 | x8
  let mut v29: i64; // d0 | d1 | stack - 0x148 | stack - 0x1c8 | stack - 0xc0 | stack - 0xd0 | x1
  let mut v30: i64; // q0 | q1 | stack - 0x140 | stack - 0x1c0 | stack - 0xb8 | stack - 0xc8 | x0
  let mut v31: u64; // d0 | stack - 0x138 | stack - 0x1b8 | stack - 0xc0 | x25 | x8
  let mut v32: u64; // d0 | stack - 0x128 | stack - 0x1a8
  let mut v33: u64; // q0 | stack - 0x120 | stack - 0x1a0
  let mut v34: u64; // d0 | stack - 0x118 | stack - 0x198
  let mut v35: u64; // q0 | stack - 0x110 | stack - 0x190
  let mut v36: u64; // d0 | stack - 0x108 | stack - 0x188
  let mut v37: u64; // q0 | stack - 0x100 | stack - 0x180
  let mut v38: u64; // d0 | stack - 0x178 | stack - 0xf8
  let mut v39: u64; // q0 | stack - 0x170 | stack - 0xf0
  let mut v40: u64; // stack - 0x168 | stack - 0xe8 | w21 | w23 | x8
  let mut v41: u32; // stack - 0x15c
  let mut v42: *mut u8; // d0 | stack - 0x158 | stack - 0x1d8 | stack - 0x200 | stack - 0xb0 | stack - 0xd0 | x0 | x1 | x10 | x11 | x19 | x23 | x25 | x27 | x28 | x8 | x9
  let mut v43: *mut u8; // q0 | stack - 0x150 | stack - 0x1d0 | stack - 0xa8 | stack - 0xc8 | x24 | x25 | x9
  let mut v44: i64; // d1 | stack - 0x148 | stack - 0x1c8 | stack - 0xa0 | stack - 0xc0
  let mut v45: i64; // q1 | stack - 0x140 | stack - 0x1c0 | stack - 0x98 | stack - 0xb8 | x0
  let mut v46: u64; // d0 | stack - 0x138 | stack - 0x1b8 | x25
  let mut v47: u64; // q0 | stack - 0x130 | stack - 0x1b0
  let mut v48: u64; // d0 | stack - 0x128 | stack - 0x1a8
  let mut v49: u64; // q0 | stack - 0x120 | stack - 0x1a0
  let mut v50: u64; // d0 | stack - 0x118 | stack - 0x198
  let mut v51: u64; // q0 | stack - 0x110 | stack - 0x190
  let mut v52: u64; // d0 | stack - 0x108 | stack - 0x188
  let mut v53: u64; // q0 | stack - 0x100 | stack - 0x180
  let mut v54: u64; // d0 | stack - 0x178 | stack - 0xf8
  let mut v55: u64; // q0 | stack - 0x170 | stack - 0xf0
  let mut v56: u64; // stack - 0x168 | stack - 0xe8 | x8
  let mut v57: *mut u8; // stack - 0xe0 | x24
  let mut v58: *mut u8; // stack - 0xd8 | x22 | x23 | x9
  let mut v59: [u8; 16]; // d0 | q0 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x1d8 | stack - 0xc8 | stack - 0xd0
  let mut v60: u64; // d1 | stack - 0x148 | stack - 0x1b8 | stack - 0x1c8 | stack - 0xa0 | stack - 0xc0 | x8
  let mut v61: i64; // q1 | stack - 0x140 | stack - 0x1c0 | stack - 0x98 | stack - 0xb8 | x0
  let mut v62: *mut u8; // d0 | stack - 0x158 | stack - 0xb0 | stack - 0xd0
  let mut v63: *mut u8; // q0 | stack - 0x150 | stack - 0xa8 | stack - 0xc8
  let mut v64: i64; // d1 | stack - 0x148 | stack - 0xa0 | stack - 0xc0
  let mut v65: i64; // q1 | stack - 0x140 | stack - 0x98 | stack - 0xb8
  let mut v66: i64; // d0 | stack - 0x1e0 | stack - 0x90
  let mut v67: i64; // q0 | stack - 0x1d8 | stack - 0x88
  let mut v68: i64; // stack - 0x1d0 | stack - 0x80 | x8
  
  __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter(&mut v9,a1,a2);
  v21 = v42;
  v3 = CONCAT44(v41,v9);
  v59._8_8_ = v43 as i64;
  v59._0_8_ = v42 as i64;
  v60 = v44;
  v61 = v45;
  if v3 != -1 { // branch-flip
    v34 = v50;
    v35 = v51;
    v36 = v52;
    v37 = v53;
    v38 = v54;
    v39 = v55;
    v40 = v56;
    v31 = v46;
    v10 = v47;
    v32 = v48;
    v33 = v49;
    v29 = v44;
    v30 = v45;
    v28._0_16_ = v59._0_16_;
    if v43 != core::ptr::null_mut__ { // branch-flip
      if 0x41 <= v43 { // branch-flip
        v17 = _namespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_;
        v14 = 4;
        v19 = 0x40 as *mut u8;
      }
      else {
        v14 = 5;
        v17 = v43;
        v20 = v42;
        loop {
          if v17 == core::ptr::null_mut__ {
            v11 = v3;
            v5._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(v45,v46);
            if v46 != 0 && SUB168(v5._0_16_,8) != 0 { // branch-flip
              if v46 <= 0x400 {
                __RNvCswNYa5su7Pa_12agent_skills12skill_action(&mut v9,&mut v11);
                v14 = CONCAT44(v41,v9);
                v59._8_8_ = v43 as i64;
                v59._0_8_ = v42 as i64;
                if v14 == 2 {
                  *(&mut a0[1] as *mut [u8; 16]) = v59._0_16_;
                  a0[3] = v44;
                  a0[4] = v45;
                  *a0 = 2;
                  v60 = v44;
                  v61 = v45;
                  /* kuna: unstructured goto to label_10542ce08 */ panic!("kuna: unstructured goto to label_10542ce08");
                }
                v21 = core::ptr::null_mut__;
                v4 = 0;
                v27 = core::ptr::null_mut__;
                v60 = v31;
                v62 = v42;
                v63 = v43;
                v64 = v44;
                v65 = v45;
                v66 = v11;
                v67 = v28._0_8_;
                v68 = v28._8_8_;
                v59._0_8_ = v29;
                v59._8_8_ = v30;
                v17 = core::ptr::null_mut__;
                v19 = core::ptr::null_mut__;
                /* kuna: unstructured goto to label_10542cea0 */ panic!("kuna: unstructured goto to label_10542cea0");
              }
              v18 = 0x10910b021;
              v16 = 4;
              v14 = 0x400;
            }
            else {
              v14 = 0x10910b021;
              v18 = 0xb;
              v16 = 3;
            }
            a0[2] = v14;
            a0[3] = v18;
            a0[4] = 0xb;
            *a0 = 2;
            a0[1] = v16;
            /* kuna: unstructured goto to label_10542ce08 */ panic!("kuna: unstructured goto to label_10542ce08");
          }
          v19 = &mut v20[1];
          v1 = *v20;
          v17 = &mut v17[-1];
          v20 = v19;
          if !((v1 == b'-' || 0xffffffe5 < (v1 as u8) as u32 - 0x7b) || 0xfffffff5 < (v1 as u8) as u32 - 0x3a) {
            break;
          }
        }
      }
    }
    else {
      v19 = _namespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_;
      v14 = 3;
      v17 = 0x4 as *mut u8;
    }
    a0[2] = v19 as i64;
    a0[3] = v17 as i64;
    a0[4] = 4;
    *a0 = 2;
    a0[1] = v14;
// label_10542ce08:
    if v3 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v3,1);
    }
    if v29 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v29,1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&mut v10);
    v13 = *a3;
    v15 = v13 ^ 0x8000000000000000;
    if 0 <= v13 {
      v15 = 2;
    }
    if v15 == 0 {
      return;
    }
  }
  else {
    *(&mut a0[1] as *mut [u8; 16]) = v59._0_16_;
    a0[3] = v44;
    a0[4] = v45;
    *a0 = 2;
    v13 = *a3;
    v15 = v13 ^ 0x8000000000000000;
    if 0 <= v13 {
      v15 = 2;
    }
    if v15 == 0 {
      return;
    }
  }
  if v15 == 1 {
    a3 = &mut a3[1];
    v13 = *a3;
  }
  if v13 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3[1],v13,1);
    return;
  }
  return;
// label_10542cea0:
  loop {
    v20 = v21;
    if v21 <= v58 { // branch-flip
      v23 = &mut v57[v21 as i64];
      v20 = v58;
      if ((v58 as i64 - v21 as i64) as u64) <= 0xf {
        v15 = 0;
        if v58 != v21 {
          loop {
            if v23[v15] == b'\n' {
              /* kuna: unstructured goto to label_10542cf78 */ panic!("kuna: unstructured goto to label_10542cf78");
            }
            v15 += 1;
            if !(v58 as i64 - v21 as i64 != v15) {
              break;
            }
          }
        }
        /* kuna: unstructured goto to label_10542d014 */ panic!("kuna: unstructured goto to label_10542d014");
      }
      v5._0_16_ = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(10,&mut v57[v21 as i64],v58 as i64 - v21 as i64);
      v15 = SUB168(v5._0_16_,8);
      if SUB168(v5._0_16_,0) != 1 {
        /* kuna: unstructured goto to label_10542d014 */ panic!("kuna: unstructured goto to label_10542d014");
      }
// label_10542cf78:
      v20 = &mut v21[v15];
      v21 = &mut v20[1];
      if (v58 <= v20 || (v23[v15] != b'\n')) {
        /* kuna: unstructured goto to label_10542cea0 */ panic!("kuna: unstructured goto to label_10542cea0");
      }
      v22 = 0;
      v3 = v21 as i64 - v19 as i64;
      v20 = v21;
      v23 = v21;
    }
    else {
// label_10542d014:
      v21 = v20;
      if v58 == v19 {
        break;
      }
      v22 = 1;
      v3 = v58 as i64 - v19 as i64;
      v20 = v19;
      v23 = v58;
    }
    if (v3 != 0 && (v18 = v3 - ((&mut v57[v23 as i64])[-1] == b'\n') as u64, v18 != 0)) {
      v23 = &mut v17[v18 - ((&mut v57[v19 as i64])[v18 + -1] == b'\r') as u64];
      v18 = v23 as i64 - v17 as i64;
      if v17 <= v23 {
        /* kuna: unstructured goto to label_10542cfd4 */ panic!("kuna: unstructured goto to label_10542cfd4");
      }
// label_10542d1b0:
      a2 = v23;
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v58,v17,a2,0x1098b9eb0);
      v42 = v19;
      v21 = v57;
      /* kuna: unstructured goto to label_10542d1cc */ panic!("kuna: unstructured goto to label_10542d1cc");
    }
    v18 = 0;
    v23 = v17;
// label_10542cfd4:
    if (v58 < v23 || ((v17 != v58 && (((v17 != core::ptr::null_mut__ && (v57[v17 as i64] <= 0xbf)) || ((v23 != v58 && (v57[v23 as i64] <= 0xbf)))))))) {
      /* kuna: unstructured goto to label_10542d1b0 */ panic!("kuna: unstructured goto to label_10542d1b0");
    }
    v19 = &mut v17[v3];
    v12 = SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(&mut v57[v17 as i64],v18),8) == 0;
    if !v12 {
      v27 = v23;
    }
    v2 = (v12 | v4) as bool;
    if !v12 {
      v4 = 1;
    }
    if !v2 {
      v26 = v17;
    }
    v17 = v19;
    v19 = v20;
    if !(!v22) {
      break;
    }
  }
  if v4 {
    if ((v58 < v27 || (v15 = v27 as i64 - v26 as i64, v27 < v26)) || ((v26 != v58 && (((v26 != core::ptr::null_mut__ && (v57[v26 as i64] <= 0xbf)) || ((v27 != v58 && (v57[v27 as i64] <= 0xbf)))))))) {
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v58); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v21 = &mut v57[v26 as i64];
  }
  else {
    v15 = 0;
    v21 = 0x1 as *mut u8;
  }
  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCswNYa5su7Pa_12agent_skills(&mut v9,v15,0,1,1);
  v17 = v42;
  if CONCAT44(v41,v9) != 1 { // branch-flip
    v19 = v43;
    if v15 != 0 {
      memcpy(v43,v21,v15);
    }
    v7 = v40 as u8;
    v8 = v40._1_1_;
    v20 = &mut a2[-(v58 as i64)];
    if v20 != core::ptr::null_mut__ {
      if a2 <= v20 {
        /* kuna: unstructured goto to label_10542d0f8 */ panic!("kuna: unstructured goto to label_10542d0f8");
      }
      if a1[v20 as i64] <= 0xbf {
        loop {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,0,v20,0x1098b9c50);
// label_10542d0f8:
          if !(v58 != core::ptr::null_mut__) {
            break;
          }
        }
      }
    }
    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCswNYa5su7Pa_12agent_skills(&mut v9,v20,0,1,1);
    if v9 & 1 == 0 {
      if a2 != v58 {
        memcpy(v43,a1,v20 as u64);
      }
      a0[5] = v66;
      a0[6] = v67;
      a0[8] = v59._0_8_;
      a0[9] = v59._8_8_;
      v13 = a3[1];
      v24 = a3[2];
      v25 = a3[3];
      a0[0x11] = *a3;
      a0[0x12] = v13;
      a0[0x13] = v24;
      a0[0x14] = v25;
      v5._8_8_ = v63 as u64;
      v5._0_8_ = v62 as u64;
      v6._8_8_ = v65;
      v6._0_8_ = v64;
      *(&mut a0[3] as *mut [u8; 16]) = v6._0_16_;
      a0[7] = v68;
      a0[0x15] = a3[4];
      *(&mut a0[1] as *mut [u8; 16]) = v5._0_16_;
      *a0 = v14;
      a0[10] = v60;
      a0[0xb] = v17 as i64;
      a0[0xc] = v19 as i64;
      a0[0xd] = v15;
      a0[0xe] = v42 as i64;
      a0[0xf] = v43 as i64;
      a0[0x10] = v20 as i64;
      *(&mut a0[0x16] as *mut u8) = v7;
      *((a0 as i64 + 0xb1) as *mut u8) = v8;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&mut v10);
      return;
    }
  }
  else {
// label_10542d1cc:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,v43);
    v42 = a2;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,v43);
  v57 = v21;
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v58);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542d1f8; symbol: __RNvCswNYa5su7Pa_12agent_skills12skill_action
// Demangled: agent_skills::skill_action
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills12skill_action(mut a0: *mut u64, mut a1: i64) // return-dupe
{
  let mut v1: u64; // stack - 0x178 | x8
  let mut v2: *mut i64; // stack - 0xb8 | x20 | x8
  let mut v3: [i64; 3]; // stack - 0x128 | stack - 0xd0 | x0 | x22
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x128 | stack - 0x130 | x22 | x26
  let mut v5: u64; // stack - 0x70
  let mut v6: bool; // tmpzr | w24 | zr
  let mut v7: i64; // x0
  let mut v8: u64; // stack - 0x130 | x26 | x8
  let mut v9: u64; // x25 | x9
  let mut v10: *mut u64; // stack - 0x170 | x20 | x24
  let mut v11: *mut i32; // stack - 0x168 | x21 | x22
  let mut v12: i64; // stack - 0x128 | stack - 0xd0 | x0 | x22
  let mut v13: [u8; 16]; // x1:x0
  let mut v14: *mut u64; // stack - 0x170 | x20 | x24
  let mut v15: *mut i32; // stack - 0x168 | stack - 0xe8 | x0 | x21 | x22
  let mut v16: i64; // stack - 0x160 | stack - 0xe0 | x1 | x23
  let mut v17: *mut u64; // d0 | d1 | stack - 0x120
  let mut v18: *mut *const (); // q0 | q1 | stack - 0x118
  let mut v19: [u8; 16]; // q1 | stack - 0x110
  let mut v20: [u8; 16]; // q0 | q2 | stack - 0x100
  let mut v21: u64; // stack - 0xf0 | x8
  let mut v22: *mut i32; // stack - 0x168 | stack - 0xe8 | x0 | x21 | x22
  let mut v23: i64; // stack - 0x160 | stack - 0xe0 | x1 | x23
  let mut v24: *mut *const (); // stack - 0xb0
  let mut v25: *mut u64; // d0 | stack - 0x120 | stack - 0xa8 | x8
  let mut v26: *mut *const (); // q0 | stack - 0x118 | stack - 0xa0
  let mut v27: [u8; 16]; // q1 | stack - 0x110 | stack - 0x98
  let mut v28: [u8; 16]; // q0 | stack - 0x100 | stack - 0x88
  let mut v29: u64; // stack - 0x78 | stack - 0xf0 | x8
  let mut v30: u64; // stack - 0x68
  
  v7 = __RNvXs0_NtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5indexeNtB5_5Index10index_into(0x1090fb985,0xc,a1 + 0x30);
  if v7 != 0 { // branch-flip
    __RNvXs3_NtCs1zTTHmHUWdm_13serde_yaml_ng5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v1,v7);
    v9 = v1 ^ 0x8000000000000000;
    if 0 <= (v1 as i64) {
      v9 = 5;
    }
    if v9 != 3 { // branch-flip
      if v9 != 6 {
        __RNvMsi_NtNtCs1zTTHmHUWdm_13serde_yaml_ng5value2deNtB7_5Value10unexpected(v3,&mut v1);
        v5 = 0x1098b9ba0;
        v30 = 0x1098b9bb0;
        v24 = __RNvXNtCslyhr8wrNgdB_10serde_core2deNtB2_10UnexpectedNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v25 = &mut v5;
        v26 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRDNtNtCslyhr8wrNgdB_10serde_core2de8ExpectedEL_NtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
        v2 = v3;
        v12 = __RINvXs7_NtCs1zTTHmHUWdm_13serde_yaml_ng5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customNtNtCs8Mbv00yxnRz_4core3fmt9ArgumentsECswNYa5su7Pa_12agent_skills(0x10940e85a,&mut v2);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&mut v1);
        /* kuna: unstructured goto to label_10542d374 */ panic!("kuna: unstructured goto to label_10542d374");
      }
      v10 = *v14 as *mut u64;
      v11 = v14[1] as *mut i32;
      v13 = __RNvNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value6tagged6nobang(v11,v14[2]);
      v17 = v14[5] as *mut u64;
      v18 = v14[6] as *mut *const ();
      v19._0_16_ = *(&mut v14[7] as *mut [u8; 16]);
      v20._0_16_ = *(&mut v14[9] as *mut [u8; 16]);
      v21 = v14[0xb];
      v4._0_16_ = *(&mut v14[3] as *mut [u8; 16]);
      v22 = SUB168(v13,0);
      v23 = SUB168(v13,8);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x60,8);
      v15 = SUB168(v13,0);
      v16 = SUB168(v13,8);
    }
    else {
      v22 = v15;
      v23 = v16;
      v4._0_8_ = 0xffffffffffffffff;
      v10 = v14;
      v11 = v15;
    }
    v8 = v4._0_8_;
    if (v16 != 4 || (*v15 != 0x646e616c)) {
      v6 = 1;
      v12 = __RNvYNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error15unknown_variantCswNYa5su7Pa_12agent_skills(v15,v16,0x1098b9b90,1);
      if v8 as *mut i64 != 0xffffffffffffffff as *mut i64 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(v4);
        v6 = 1;
      }
    }
    else if v4._0_8_ as *mut i64 != 0xfffffffffffffffe as *mut i64 { // branch-flip
      v25 = v17;
      v26 = v18;
      v27._0_16_ = v19._0_16_;
      v28._0_16_ = v20._0_16_;
      v29 = v21;
      v2 = v4._0_8_ as *mut i64;
      v24 = v4._8_8_ as *mut *const ();
      v12 = __RNvXs2_NtNtCs1zTTHmHUWdm_13serde_yaml_ng5value2deNtB5_19VariantDeserializerNtNtCslyhr8wrNgdB_10serde_core2de13VariantAccess12unit_variant(&mut v2);
      v6 = v12 != 0;
    }
    else {
      v6 = 1;
      v12 = v4._8_8_;
    }
    if v10 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v10,1);
    }
    if (v9 != 3 && (v9 != 6)) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&mut v1);
    }
    if v6 {
// label_10542d374:
      v2 = v3;
      v24 = __RNvXs4_NtCs1zTTHmHUWdm_13serde_yaml_ng5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v3[0] = v12;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v4[8],0x10940ec3e,&mut v2);
      v4._0_8_ = 2;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v3[0]);
      a0[1] = v4._0_8_;
      a0[2] = v4._8_8_;
      a0[3] = v17 as u64;
      a0[4] = v18 as u64;
      *a0 = 2;
      return;
    }
    v8 = 1;
  }
  else {
    v8 = 0;
  }
  *a0 = v8;
  a0[1] = v12;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542d488; symbol: __RNvCswNYa5su7Pa_12agent_skills15skill_file_path
// Demangled: agent_skills::skill_file_path
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills15skill_file_path(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: i64; // stack - 0x58 | x1
  let mut v2: *mut (); // x0 | x21
  let mut v3: u64; // x10 | x9
  let mut v4: u64; // x22
  let mut v5: *mut (); // stack - 0x50 | x20
  let mut v6: u64; // stack - 0x48 | x19
  
  v3 = *((a1 as i64 + 0x88) as *mut u64) ^ 0x8000000000000000;
  if 0 <= (*((a1 as i64 + 0x88) as *mut u64) as i64) {
    v3 = 2;
  }
  if v3 != 1 {
    if v3 != 2 {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090fb991,0xbf,0x1098b9c68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&mut v1,*((a1 as i64 + 0x90) as *mut u64),*((a1 as i64 + 0x98) as *mut u64),0);
    if 0 <= (v6 as i64) { // branch-flip
      if v6 == 0 {
        *a0 = 0;
        a0[1] = 1;
        a0[2] = 0;
// label_10542d588:
        if 1 <= v1 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1); // tail-call
          return;
        }
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = 1;
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v6,1) as *mut ();
      if v2 != core::ptr::null_mut__ {
        memcpy(v2,v5,v6);
        *a0 = v6;
        a0[1] = v2 as u64;
        a0[2] = v6;
        /* kuna: unstructured goto to label_10542d588 */ panic!("kuna: unstructured goto to label_10542d588");
      }
    }
    else {
      v4 = 0;
    }
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v4,v6) as *mut ();
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a1 as i64 + 0x90); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542d5bc; symbol: __RNvCswNYa5su7Pa_12agent_skills16delta_help_skill
// Demangled: agent_skills::delta_help_skill
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills16delta_help_skill(mut a0: *mut i64)
{
  let mut v1: i64; // d1 | stack - 0x268 | stack - 0xf8 | x8
  let mut v2: [u64; 23]; // stack - 0x268
  let mut v3: i64; // d0 | q1 | stack - 0x1b0 | stack - 0x260 | stack - 0xf0
  let mut v4: i64; // d0 | q0 | stack - 0x1a8 | stack - 0x258 | stack - 0xe8
  let mut v5: i64; // d1 | d2 | q0 | stack - 0x1a0 | stack - 0x250 | stack - 0xe0
  let mut v6: i64; // d0 | q1 | q2 | stack - 0x198 | stack - 0x248 | stack - 0xd8
  let mut v7: i64; // d0 | d2 | q0 | stack - 0x190 | stack - 0x240 | stack - 0xd0
  let mut v8: *mut i64; // d1 | q0 | q2 | stack - 0x188 | stack - 0x238 | stack - 0xc8 | x8
  let mut v9: i64; // d0 | d1 | q1 | stack - 0x180 | stack - 0x230 | stack - 0xc0 | x8
  let mut v10: i64; // d0 | q0 | q1 | stack - 0x178 | stack - 0x228 | stack - 0xb8
  let mut v11: i64; // d2 | d3 | q0 | stack - 0x170 | stack - 0x220 | stack - 0xb0
  let mut v12: i64; // d1 | q2 | q3 | stack - 0x168 | stack - 0x218 | stack - 0xa8
  let mut v13: i64; // d1 | d3 | q1 | stack - 0x160 | stack - 0x210 | stack - 0xa0
  let mut v14: i64; // d0 | q1 | q3 | stack - 0x158 | stack - 0x208 | stack - 0x98
  let mut v15: i64; // d2 | d3 | q0 | stack - 0x150 | stack - 0x200 | stack - 0x90
  let mut v16: i64; // d1 | q2 | q3 | stack - 0x148 | stack - 0x1f8 | stack - 0x88
  let mut v17: i64; // d0 | q1 | stack - 0x140 | stack - 0x1f0 | stack - 0x80
  let mut v18: i64; // d0 | q0 | stack - 0x138 | stack - 0x1e8 | stack - 0x78
  let mut v19: i64; // d0 | d1 | q0 | stack - 0x130 | stack - 0x1e0 | stack - 0x70
  let mut v20: i64; // d1 | q0 | q1 | stack - 0x128 | stack - 0x1d8 | stack - 0x68
  let mut v21: i64; // d2 | d4 | q1 | stack - 0x120 | stack - 0x1d0 | stack - 0x60
  let mut v22: i64; // d0 | q2 | q4 | stack - 0x118 | stack - 0x1c8 | stack - 0x58
  let mut v23: i64; // d0 | d1 | q0 | stack - 0x110 | stack - 0x1c0 | stack - 0x50
  let mut v24: i64; // q0 | q1 | stack - 0x108 | stack - 0x1b8 | stack - 0x48 | x8
  let mut v25: i64; // d0 | stack - 0x1b0 | stack - 0xf0
  let mut v26: i64; // q0 | stack - 0x1a8 | stack - 0xe8
  let mut v27: i64; // d2 | stack - 0x1a0 | stack - 0xe0
  let mut v28: i64; // q2 | stack - 0x198 | stack - 0xd8
  let mut v29: i64; // d0 | stack - 0xd0
  let mut v30: *mut i64; // q0 | stack - 0xc8 | x8
  let mut v31: i64; // d1 | stack - 0x180 | stack - 0xc0 | x8
  let mut v32: i64; // q1 | stack - 0x178 | stack - 0xb8
  let mut v33: i64; // d2 | stack - 0x170 | stack - 0xb0
  let mut v34: i64; // q2 | stack - 0x168 | stack - 0xa8
  let mut v35: i64; // d3 | stack - 0x160 | stack - 0xa0
  let mut v36: i64; // q3 | stack - 0x158 | stack - 0x98
  let mut v37: i64; // d2 | stack - 0x150 | stack - 0x90
  let mut v38: i64; // q2 | stack - 0x148 | stack - 0x88
  let mut v39: i64; // d0 | stack - 0x140 | stack - 0x80
  let mut v40: i64; // q0 | stack - 0x138 | stack - 0x78
  let mut v41: i64; // d1 | stack - 0x130 | stack - 0x70
  let mut v42: i64; // q1 | stack - 0x128 | stack - 0x68
  let mut v43: i64; // d2 | stack - 0x120 | stack - 0x60
  let mut v44: i64; // q2 | stack - 0x118 | stack - 0x58
  let mut v45: i64; // d1 | stack - 0x110 | stack - 0x50
  let mut v46: i64; // q1 | stack - 0x108 | stack - 0x48
  
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9c80);
  if (v31 != 10 || (*v30 != 0x65682d61746c6564 || *(&mut v30[1] as *mut i16) != 0x706c)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542d7f8 */ panic!("kuna: unstructured goto to label_10542d7f8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9cb0);
  if (v31 != 10 || (*v30 != 0x65682d61746c6564 || *(&mut v30[1] as *mut i16) != 0x706c)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542d7f8 */ panic!("kuna: unstructured goto to label_10542d7f8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9ce0);
  if (v31 != 10 || (*v30 != 0x65682d61746c6564 || *(&mut v30[1] as *mut i16) != 0x706c)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542d7f8 */ panic!("kuna: unstructured goto to label_10542d7f8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9d10);
  if (v31 != 10 || (*v30 != 0x65682d61746c6564 || *(&mut v30[1] as *mut i16) != 0x706c)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542d7f8 */ panic!("kuna: unstructured goto to label_10542d7f8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9d40);
  if (v31 != 10 || (*v30 != 0x65682d61746c6564 || *(&mut v30[1] as *mut i16) != 0x706c)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542d7f8 */ panic!("kuna: unstructured goto to label_10542d7f8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9d70);
  if (v31 != 10 || (*v30 != 0x65682d61746c6564 || *(&mut v30[1] as *mut i16) != 0x706c)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542d7f8 */ panic!("kuna: unstructured goto to label_10542d7f8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9da0);
  if (v31 != 10 || (*v30 != 0x65682d61746c6564 || *(&mut v30[1] as *mut i16) != 0x706c)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v17 = v39;
    v18 = v40;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    v9 = v31;
    v10 = v32;
    if v1 != 2 {
// label_10542d7f8:
      a0[0x10] = v18;
      a0[0x11] = v19;
      a0[0x12] = v20;
      a0[0x13] = v21;
      a0[0x14] = v22;
      a0[0x15] = v23;
      a0[0x16] = v24;
      a0[8] = v10;
      a0[9] = v11;
      a0[10] = v12;
      a0[0xb] = v13;
      a0[0xc] = v14;
      a0[0xd] = v15;
      a0[0xe] = v16;
      a0[0xf] = v17;
      a0[4] = v6;
      a0[5] = v7;
      a0[6] = v8 as i64;
      a0[7] = v9;
      *a0 = v1;
      a0[1] = v3;
      a0[2] = v4;
      a0[3] = v5;
      return;
    }
  }
  v2[0] = 2;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtB4_3ops12control_flow11ControlFlowNtCswNYa5su7Pa_12agent_skills5SkillEEB1i_(v2);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10910affc,0x25,0x1098b9dd0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542dac4; symbol: __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter
// Demangled: agent_skills::parse_frontmatter
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64) // return-dupe x4
{
  let mut v1: *mut u64; // x27
  let mut v2: u8; // w8
  let mut v3: [u8; 16]; // stack - 0x168 | x1:x0
  let mut v4: u64; // stack - 0x1d0 | stack - 0x1d8 | x8
  let mut v5: *mut u64; // stack - 0x1c8 | x26 | x28 | x8
  let mut v6: i64; // stack - 0x1d0 | stack - 0x1d8 | x8
  let mut v7: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x140 | x8
  let mut v8: *mut u64; // q0 | stack - 0x100 | stack - 0x1a8 | stack - 0x1b8 | x22 | x24
  let mut v9: i64; // d0 | stack - 0x108 | x8
  let mut v10: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x140 | stack - 0x180 | x21 | x8
  let mut v11: u64; // stack - 0x88
  let mut v12: [u8; 17]; // stack - 0x71
  let mut v13: *mut i16; // stack - 0x1b0 | x0 | x21
  let mut v14: *mut u64; // stack - 0x178 | x0 | x20
  let mut v15: *mut u64; // x1 | x20 | x26
  let mut v16: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x180 | x21
  let mut v17: i64; // stack - 0x1c0 | x22
  let mut v18: *mut u64; // q0 | stack - 0x100 | stack - 0x1a8 | stack - 0x1b8 | x1 | x20 | x22 | x24 | x26
  let mut v19: *mut u64; // x23 | x28
  let mut v20: *mut u64; // stack - 0x1c8 | x23 | x26 | x28 | x8
  let mut v21: u64; // d0 | ram 0x106fe7210 | ram 0x107e21ea0 | stack - 0x170 | x23
  let mut v22: *mut u64; // q0 | stack - 0x100 | x22 | x24
  let mut v23: *mut u64; // q0 | stack - 0x100 | stack - 0x1a8 | x22 | x24
  let mut v24: *mut u64; // stack - 0x1c8 | x23 | x26 | x28 | x8
  let mut v25: u64; // q0 | ram 0x106fe7218 | ram 0x107e21ea8
  let mut v26: *mut u64; // stack - 0x1c8 | x26 | x28 | x8
  let mut v27: i64; // stack - 0x1c0 | x22
  let mut v28: *mut i16; // stack - 0x1b0 | x0 | x21
  let mut v29: u64; // stack - 0x1a8 | x24
  let mut v30: *mut u64; // q0 | stack - 0x138 | stack - 0x178 | x20
  let mut v31: [u8; 16]; // q1 | stack - 0x128 | stack - 0x130 | stack - 0x170 | x23
  let mut v32: [u8; 16]; // q0 | stack - 0x120 | stack - 0x160
  let mut v33: u64; // stack - 0x110 | stack - 0x150 | x8
  let mut v34: *mut u64; // q0 | stack - 0x138
  let mut v35: u64; // stack - 0x130
  let mut v36: u64; // stack - 0x128
  let mut v37: [u8; 16]; // q0 | stack - 0x120
  let mut v38: u64; // stack - 0x110 | x8
  let mut v39: *mut u64; // q0 | stack - 0x100 | x22 | x24
  let mut v40: u64; // d1 | stack - 0xf8
  let mut v41: u64; // q1 | stack - 0xf0
  let mut v42: [u8; 16]; // q0 | stack - 0xe8
  let mut v43: [u8; 16]; // q1 | stack - 0xd8
  let mut v44: u64; // d0 | stack - 0xc8
  let mut v45: u64; // q0 | stack - 0xc0
  let mut v46: u64; // d1 | stack - 0xb8
  let mut v47: u64; // q1 | stack - 0xb0
  let mut v48: u64; // d0 | stack - 0xa8
  let mut v49: u64; // q0 | stack - 0xa0
  let mut v50: u64; // d1 | stack - 0x98
  let mut v51: u64; // q1 | stack - 0x90
  let mut v52: u64; // stack - 0x80
  
  v3._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre18trim_start_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(a1,a2);
  v15 = SUB168(v3._0_16_,8);
  v13 = SUB168(v3._0_16_,0);
  if ((0x3 as *mut u64) <= v15 && (*v13 == 0x2d2d && *(&mut v13[1] as *mut u8) == b'-')) {
    v17 = 0;
    v19 = core::ptr::null_mut__;
    v6 = 0;
    v26 = 0x8 as *mut u64;
    v27 = 0;
    loop {
      if *((v13 as i64 + v19 as i64) as *mut u8) == b'\n' && ((v19 as i64 + 4) as *mut u64) <= v15 {
        v18 = (v15 as i64 - 4) as *mut u64;
        if (0xfffffffffffffffc as *mut u64) <= v19 {
          /* kuna: unstructured goto to label_10542de58 */ panic!("kuna: unstructured goto to label_10542de58");
        }
        if *((v13 as i64 + v19 as i64 + 1) as *mut [u8; 3]) == 0x2d2d2d {
          v18 = v15;
          if (v15 as i64 - 4) as *mut u64 != v19 {
            v2 = *((v13 as i64 + v19 as i64 + 4) as *mut u8);
            v18 = (v19 as i64 + 5) as *mut u64;
            if v2 != b'\n' {
              if ((v15 <= v18 || (v2 != b'\r')) || (*((v13 as i64 + v19 as i64 + 5) as *mut u8) != b'\n')) {
                /* kuna: unstructured goto to label_10542db80 */ panic!("kuna: unstructured goto to label_10542db80");
              }
              v18 = (v19 as i64 + 6) as *mut u64;
            }
          }
          if v17 == v6 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(&mut v6);
          }
          v26[v17] = v18 as u64;
          v17 += 1;
          v27 = v17;
        }
      }
// label_10542db80:
      v5 = v26;
      v4 = v6;
      v19 = (v19 as i64 + 1) as *mut u64;
      if !(v15 != v19) {
        break;
      }
    }
    if v17 == 0 {
      *a0 = dat_107dbc6c0;
      if v6 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v6 << 3,8);
      return;
    }
    v1 = &mut v26[v17];
    v22 = core::ptr::null_mut__;
    v20 = v26;
// label_10542dc48:
    v24 = v20;
    loop {
      v19 = &mut v20[1];
      v23 = *v20 as *mut u64;
      if v23 != core::ptr::null_mut__ {
        if v15 <= v23 { // branch-flip
          if v15 != v23 {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,0,v23,0x1098b9de8); // return-dupe
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
        }
        else if *((v13 as i64 + v23 as i64) as *mut u8) <= 0xbf {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,0,v23,0x1098b9de8);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
        }
      }
      v8 = 0x8000000000000000 as *mut u64;
      v28 = v13;
      v29 = v23;
      __RNvXs_NtCs1zTTHmHUWdm_13serde_yaml_ng2deNtB4_12DeserializerNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v7,&mut v8);
      if v7 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
        break;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng2de12DeserializerECswNYa5su7Pa_12agent_skills(&mut v8);
      v20 = v19;
      v24 = v19;
      if v19 == v1 {
        if v4 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 << 3,8);
        }
        v18 = v22;
        if v22 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10542dd64 */ panic!("kuna: unstructured goto to label_10542dd64");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,1) as *mut u64;
        if v14 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
        }
        *v14 = dat_1090fb965;
        v14[1] = dat_1090fb96d;
        v14[2] = dat_1090fb975;
        v14[3] = dat_1090fb97d;
        v16 = 0x20 as *mut *mut *mut *mut *mut *mut *mut u64;
        v21 = 0x20;
        /* kuna: unstructured goto to label_10542de0c */ panic!("kuna: unstructured goto to label_10542de0c");
      }
    }
    v31._8_8_ = v36;
    v31._0_8_ = v35;
    v10 = v7;
    v30 = v34;
    v32._0_16_ = v37._0_16_;
    v33 = v38;
    v11 = 0x1090fb8b0;
    v52 = 0x10;
    v7 = 0x1098b9e00 as *mut *mut *mut *mut *mut *mut *mut u64;
    v34 = 0x5 as *mut u64;
    __RINvMNtCs1zTTHmHUWdm_13serde_yaml_ng2deNtB3_12Deserializer2deNtCswNYa5su7Pa_12agent_skills16SkillFrontmatterNCINvXs0_B3_BB_NtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_structNtNvXNvBZ_s_1__BX_NtB1Z_11Deserialize11deserialize9___VisitorE0EBZ_(&mut v9,&mut v10,&mut v11,&mut v7);
    if v9 == -1 {
      /* kuna: unstructured goto to label_10542dd04 */ panic!("kuna: unstructured goto to label_10542dd04");
    }
    if v23 == core::ptr::null_mut__ {
// label_10542de7c:
      *(a0[4] as *mut u64) = v44;
      *(&mut a0[4][8] as *mut u64) = v45;
      *(a0[5] as *mut u64) = v46;
      *(&mut a0[5][8] as *mut u64) = v47;
      *(a0[6] as *mut u64) = v48;
      *(&mut a0[6][8] as *mut u64) = v49;
      *(a0[7] as *mut u64) = v50;
      *(&mut a0[7][8] as *mut u64) = v51;
      *(*a0 as *mut i64) = v9;
      *(&mut (*a0)[8] as *mut *mut u64) = v39;
      *(a0[1] as *mut u64) = v40;
      *(&mut a0[1][8] as *mut u64) = v41;
      a0[2] = v42._0_16_;
      a0[3] = v43._0_16_;
      *(a0[8] as *mut i64) = v13 as i64 + v23 as i64;
      *(&mut a0[8][8] as *mut i64) = v15 as i64 - v23 as i64;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng2de12DeserializerECswNYa5su7Pa_12agent_skills(&mut v8);
      if v4 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 << 3,8);
      }
      if v22 == core::ptr::null_mut__ {
        return;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v22);
      return;
    }
    if v15 <= v23 { // branch-flip
      if v15 == v23 {
        /* kuna: unstructured goto to label_10542de7c */ panic!("kuna: unstructured goto to label_10542de7c");
      }
    }
    else if 0xc0 <= *((v13 as i64 + v23 as i64) as *mut u8) {
      /* kuna: unstructured goto to label_10542de7c */ panic!("kuna: unstructured goto to label_10542de7c");
    }
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,v23,v15,0x1098b9e50);
    v18 = v23;
// label_10542de58:
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v19 as i64 + 1,v19 as i64 + 4,v15,0x1098b9e68);
    /* kuna: unstructured goto to label_10542de70 */ panic!("kuna: unstructured goto to label_10542de70");
  }
  v21 = dat_106fe7210;
  v25 = dat_106fe7218;
// label_10542db24:
  *(*a0 as *mut u64) = v21;
  *(&mut (*a0)[8] as *mut u64) = v25;
  return;
// label_10542dd04:
  v18 = v39;
  if v22 != core::ptr::null_mut__ {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v22);
  }
  v20 = &mut v24[1];
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng2de12DeserializerECswNYa5su7Pa_12agent_skills(&mut v8);
  v22 = v18;
  if v20 == v1 {
    /* kuna: unstructured goto to label_10542dd28 */ panic!("kuna: unstructured goto to label_10542dd28");
  }
  /* kuna: unstructured goto to label_10542dc48 */ panic!("kuna: unstructured goto to label_10542dc48");
// label_10542dd28:
  if v4 != 0 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 << 3,8);
    v23 = v18;
  }
  else {
// label_10542de70:
    v23 = v18;
  }
// label_10542dd64:
  v10 = core::ptr::null_mut__;
  v30 = 0x1 as *mut u64;
  v3._8_8_ = 0;
  v3._0_8_ = v31._8_8_;
  v31._0_16_ = v3._0_16_ << 0x40;
  v35 = 0x60000020;
  v7 = &mut v10 as *mut *mut *mut *mut *mut *mut *mut u64;
  v34 = 0x1098b9fb0 as *mut u64;
  v8 = v18;
  if __RNvXs4_NtCs1zTTHmHUWdm_13serde_yaml_ng5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v8,&mut v7) != 0 {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b9c7,0x37,v12,0x1098b9f00,0x1098b9fe0);
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,0,v23,0x1098b9de8);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
  }
  v14 = v30;
  v16 = v10;
  v21 = v31._0_8_;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v18);
// label_10542de0c:
  *(a0[1] as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v16;
  *(&mut a0[1][8] as *mut *mut u64) = v14;
  *(a0[2] as *mut u64) = v21;
  v21 = dat_107e21ea0;
  v25 = dat_107e21ea8;
  /* kuna: unstructured goto to label_10542db24 */ panic!("kuna: unstructured goto to label_10542db24");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542df24; symbol: __RNvCswNYa5su7Pa_12agent_skills19is_delta_help_skill
// Demangled: agent_skills::is_delta_help_skill
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills19is_delta_help_skill(mut a0: *mut ()) -> bool // return-dupe
{
  if *((a0 as i64 + 0x38) as *mut i64) != 10 {
    return 0;
  }
  if **((a0 as i64 + 0x30) as *mut *mut i64) == 0x65682d61746c6564 && *(&mut (*((a0 as i64 + 0x30) as *mut *mut i64))[1] as *mut i16) == 0x706c {
    return *((a0 as i64 + 0x88) as *mut i64) == -0x8000000000000000;
  }
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542df78; symbol: __RNvCswNYa5su7Pa_12agent_skills19report_landed_skill
// Demangled: agent_skills::report_landed_skill
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills19report_landed_skill(mut a0: *mut i64)
{
  let mut v1: i64; // d1 | stack - 0x268 | stack - 0xf8 | x8
  let mut v2: [u64; 23]; // stack - 0x268
  let mut v3: i64; // d0 | q1 | stack - 0x1b0 | stack - 0x260 | stack - 0xf0
  let mut v4: i64; // d0 | q0 | stack - 0x1a8 | stack - 0x258 | stack - 0xe8
  let mut v5: i64; // d1 | d2 | q0 | stack - 0x1a0 | stack - 0x250 | stack - 0xe0
  let mut v6: i64; // d0 | q1 | q2 | stack - 0x198 | stack - 0x248 | stack - 0xd8
  let mut v7: i64; // d0 | d2 | q0 | stack - 0x190 | stack - 0x240 | stack - 0xd0
  let mut v8: *mut i64; // d1 | q0 | q2 | stack - 0x188 | stack - 0x238 | stack - 0xc8 | x8
  let mut v9: i64; // d0 | d1 | q1 | stack - 0x180 | stack - 0x230 | stack - 0xc0 | x8
  let mut v10: i64; // d0 | q0 | q1 | stack - 0x178 | stack - 0x228 | stack - 0xb8
  let mut v11: i64; // d2 | d3 | q0 | stack - 0x170 | stack - 0x220 | stack - 0xb0
  let mut v12: i64; // d1 | q2 | q3 | stack - 0x168 | stack - 0x218 | stack - 0xa8
  let mut v13: i64; // d1 | d3 | q1 | stack - 0x160 | stack - 0x210 | stack - 0xa0
  let mut v14: i64; // d0 | q1 | q3 | stack - 0x158 | stack - 0x208 | stack - 0x98
  let mut v15: i64; // d2 | d3 | q0 | stack - 0x150 | stack - 0x200 | stack - 0x90
  let mut v16: i64; // d1 | q2 | q3 | stack - 0x148 | stack - 0x1f8 | stack - 0x88
  let mut v17: i64; // d0 | q1 | stack - 0x140 | stack - 0x1f0 | stack - 0x80
  let mut v18: i64; // d0 | q0 | stack - 0x138 | stack - 0x1e8 | stack - 0x78
  let mut v19: i64; // d0 | d1 | q0 | stack - 0x130 | stack - 0x1e0 | stack - 0x70
  let mut v20: i64; // d1 | q0 | q1 | stack - 0x128 | stack - 0x1d8 | stack - 0x68
  let mut v21: i64; // d2 | d4 | q1 | stack - 0x120 | stack - 0x1d0 | stack - 0x60
  let mut v22: i64; // d0 | q2 | q4 | stack - 0x118 | stack - 0x1c8 | stack - 0x58
  let mut v23: i64; // d0 | d1 | q0 | stack - 0x110 | stack - 0x1c0 | stack - 0x50
  let mut v24: i64; // q0 | q1 | stack - 0x108 | stack - 0x1b8 | stack - 0x48 | x8
  let mut v25: i64; // d0 | stack - 0x1b0 | stack - 0xf0
  let mut v26: i64; // q0 | stack - 0x1a8 | stack - 0xe8
  let mut v27: i64; // d2 | stack - 0x1a0 | stack - 0xe0
  let mut v28: i64; // q2 | stack - 0x198 | stack - 0xd8
  let mut v29: i64; // d0 | stack - 0xd0
  let mut v30: *mut i64; // q0 | stack - 0xc8 | x8
  let mut v31: i64; // d1 | stack - 0x180 | stack - 0xc0 | x8
  let mut v32: i64; // q1 | stack - 0x178 | stack - 0xb8
  let mut v33: i64; // d2 | stack - 0x170 | stack - 0xb0
  let mut v34: i64; // q2 | stack - 0x168 | stack - 0xa8
  let mut v35: i64; // d3 | stack - 0x160 | stack - 0xa0
  let mut v36: i64; // q3 | stack - 0x158 | stack - 0x98
  let mut v37: i64; // d2 | stack - 0x150 | stack - 0x90
  let mut v38: i64; // q2 | stack - 0x148 | stack - 0x88
  let mut v39: i64; // d0 | stack - 0x140 | stack - 0x80
  let mut v40: i64; // q0 | stack - 0x138 | stack - 0x78
  let mut v41: i64; // d1 | stack - 0x130 | stack - 0x70
  let mut v42: i64; // q1 | stack - 0x128 | stack - 0x68
  let mut v43: i64; // d2 | stack - 0x120 | stack - 0x60
  let mut v44: i64; // q2 | stack - 0x118 | stack - 0x58
  let mut v45: i64; // d1 | stack - 0x110 | stack - 0x50
  let mut v46: i64; // q1 | stack - 0x108 | stack - 0x48
  
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9c80);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9cb0);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9ce0);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9d10);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9d40);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9d70);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9da0);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v17 = v39;
    v18 = v40;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    v9 = v31;
    v10 = v32;
    if v1 != 2 {
// label_10542e1a8:
      a0[0x10] = v18;
      a0[0x11] = v19;
      a0[0x12] = v20;
      a0[0x13] = v21;
      a0[0x14] = v22;
      a0[0x15] = v23;
      a0[0x16] = v24;
      a0[8] = v10;
      a0[9] = v11;
      a0[10] = v12;
      a0[0xb] = v13;
      a0[0xc] = v14;
      a0[0xd] = v15;
      a0[0xe] = v16;
      a0[0xf] = v17;
      a0[4] = v6;
      a0[5] = v7;
      a0[6] = v8 as i64;
      a0[7] = v9;
      *a0 = v1;
      a0[1] = v3;
      a0[2] = v4;
      a0[3] = v5;
      return;
    }
  }
  v2[0] = 2;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtB4_3ops12control_flow11ControlFlowNtCswNYa5su7Pa_12agent_skills5SkillEEB1i_(v2);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10910b052,0x28,0x1098b9e80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542e474; symbol: __RNvCswNYa5su7Pa_12agent_skills20land_selection_skill
// Demangled: agent_skills::land_selection_skill
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills20land_selection_skill(mut a0: *mut i64, mut a1: *mut u64)
{
  let mut v1: *mut i64; // stack - 0x200 | stack - 0x208 | x23 | x27 | x8
  let mut v2: *mut (); // stack - 0x100 | x24
  let mut v3: u64; // stack - 0xd0 | x23
  let mut v4: [u8; 16]; // d0 | stack - 0x1e8 | stack - 0x2c0 | x8
  let mut v5: i64; // d0 | stack - 0x1e8 | stack - 0x2c0 | x8
  let mut v6: *mut *mut *mut *mut u64; // stack - 0xc0 | x1 | x8
  let mut v7: *mut *mut *mut u64; // stack - 0xd8 | x1
  let mut v8: *mut *mut *mut *mut u64; // stack - 0xf0 | x1 | x8
  let mut v9: [u8; 8]; // q1 | q2 | stack - 0x150 | x0 | x1
  let mut v10: *mut *mut *mut u64; // stack - 0x110 | x8
  let mut v11: i64; // stack - 0x108 | x23
  let mut v12: [u8; 16]; // q0 | stack - 0x108 | stack - 0x130 | stack - 0xd0 | x1
  let mut v13: [u8; 16]; // q0 | q3 | stack - 0x140 | x8
  let mut v14: i64; // q1 | stack - 0x190 | stack - 0x268 | x8
  let mut v15: *mut i64; // stack - 0x200 | stack - 0x208 | x8
  let mut v16: *mut [u8; 16]; // stack - 0x128 | x0
  let mut v17: i64; // stack - 0x108 | stack - 0x1e8 | x23 | x8
  let mut v18: u64; // stack - 0xf8 | x25 | x8 | x9
  let mut v19: *mut i64; // stack - 0x1f0 | stack - 0x200 | x23 | x27 | x28 | x8
  let mut v20: i64; // stack - 0x258 | x26
  let mut v21: *mut i64; // stack - 0x1f0 | x23 | x28
  let mut v22: i64; // d0 | q0 | stack - 0x1e0 | stack - 0x2b8
  let mut v23: i64; // d1 | q0 | stack - 0x1d8 | stack - 0x2b0
  let mut v24: i64; // d1 | q1 | stack - 0x1d0 | stack - 0x2a8
  let mut v25: i64; // d0 | q1 | stack - 0x1c8 | stack - 0x2a0
  let mut v26: i64; // q0 | stack - 0x1c0 | stack - 0x298
  let mut v27: i64; // d1 | stack - 0x1b8 | stack - 0x290
  let mut v28: i64; // q1 | stack - 0x1b0 | stack - 0x288
  let mut v29: i64; // d0 | stack - 0x1a8 | stack - 0x280
  let mut v30: i64; // q0 | stack - 0x1a0 | stack - 0x278
  let mut v31: i64; // d1 | stack - 0x198 | stack - 0x270
  let mut v32: i64; // d0 | stack - 0x188 | stack - 0x260 | x8
  let mut v33: i64; // q0 | stack - 0x180 | stack - 0x258 | x26 | x8
  let mut v34: i64; // d1 | stack - 0x178 | stack - 0x250
  let mut v35: i64; // q1 | stack - 0x170 | stack - 0x248
  let mut v36: i64; // d0 | stack - 0x168 | stack - 0x240
  let mut v37: i64; // q0 | stack - 0x160 | stack - 0x238
  let mut v38: i64; // d1 | stack - 0x158 | stack - 0x230
  let mut v39: i64; // q1 | stack - 0x228
  let mut v40: i64; // d0 | stack - 0x220
  let mut v41: i64; // q0 | stack - 0x140 | stack - 0x218
  let mut v42: i64; // stack - 0x138 | stack - 0x210 | x8
  let mut v43: *mut i64; // stack - 0x1f0 | stack - 0x200 | stack - 0x208 | x23 | x27 | x28 | x8
  let mut v44: u64; // stack - 0x1f8 | x9
  let mut v45: *mut i64; // stack - 0x1f0 | x23 | x28
  let mut v46: i64; // d0 | q0 | stack - 0x1e0 | stack - 0x2b8
  let mut v47: i64; // d1 | q0 | stack - 0x1d8 | stack - 0x2b0
  let mut v48: i64; // d1 | q1 | stack - 0x1d0 | stack - 0x2a8
  let mut v49: i64; // q1 | stack - 0x1c8
  let mut v50: i64; // d2 | stack - 0x1c0
  let mut v51: i64; // d1 | q2 | stack - 0x1b8 | x0
  let mut v52: i64; // d0 | q1 | stack - 0x1b0 | x1
  let mut v53: i64; // d0 | q0 | stack - 0x1a8
  let mut v54: i64; // d1 | q0 | stack - 0x1a0 | x0
  let mut v55: i64; // d1 | q1 | stack - 0x198 | x1
  let mut v56: i64; // d2 | q1 | stack - 0x190
  let mut v57: i64; // d0 | q2 | stack - 0x188
  let mut v58: i64; // d3 | q0 | stack - 0x180
  let mut v59: i64; // d1 | q3 | stack - 0x178
  let mut v60: [u8; 16]; // d0 | q0 | q1 | stack - 0x170
  let mut v61: [u8; 16]; // d1 | q0 | q1 | stack - 0x160 | x0 | x8
  let mut v62: *mut *mut u64; // d0 | stack - 0x148 | x1
  let mut v63: u64; // stack - 0x120 | stack - 0xc8 | stack - 0xf8 | x8
  let mut v64: *mut (); // stack - 0x100 | x24
  let mut v65: u64; // stack - 0xf8 | x25 | x8
  let mut v66: *mut *const (); // stack - 0xe8
  let mut v67: u64; // stack - 0xd0 | x23
  let mut v68: u64; // stack - 0xc8 | x1 | x8
  let mut v69: *mut *const (); // stack - 0xb8
  let mut v70: *mut *mut *mut *mut u64; // stack - 0xb0 | x8
  let mut v71: *mut *const (); // stack - 0xa8
  let mut v72: *mut u8; // stack - 0xa0 | x8
  let mut v73: *mut *const (); // stack - 0x98
  let mut v74: *mut u8; // stack - 0x90 | x8
  let mut v75: *mut *const (); // stack - 0x88
  let mut v76: *mut u8; // stack - 0x80 | x8
  let mut v77: *mut *const (); // stack - 0x78
  
  v4 = -0x8000000000000000;
  __RNvCswNYa5su7Pa_12agent_skills11parse_skill(&mut v5,0x10910b07a,0x8d0,&mut v4);
  if v5 == 2 {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b94a,0x31,&mut v4,0x1098b9ee0,0x1098b9e98);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x18); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v36 = v60._8_8_;
  v37 = v61._0_8_;
  v38 = v61._8_8_;
  v39 = v9._0_8_ as i64;
  v40 = v62 as i64;
  v41 = v13._0_8_;
  v42 = v13._8_8_;
  v29 = v53;
  v30 = v54;
  v31 = v55;
  v14 = v56;
  v32 = v57;
  v33 = v58;
  v34 = v59;
  v35 = v60._0_8_;
  v4 = v5;
  v22 = v46;
  v23 = v47;
  v24 = v48;
  v25 = v49;
  v26 = v50;
  v27 = v51;
  v28 = v52;
  v44 = *a1;
  v1 = a1[1] as *mut i64;
  v21 = &mut v1[a1[2] * 0x17];
  v15 = v1;
  v43 = v1;
  v45 = v21;
  if a1[2] != 0 {
    loop {
      v19 = &mut v1[0x17];
      v17 = *v1;
      if v17 == 2 {
        /* kuna: unstructured goto to label_10542e80c */ panic!("kuna: unstructured goto to label_10542e80c");
      }
      v46 = v1[1];
      v47 = v1[2];
      v48 = v1[3];
      v49 = v1[4];
      v50 = v1[5];
      v51 = v1[6];
      v52 = v1[7];
      v53 = v1[8];
      v54 = v1[9];
      v55 = v1[10];
      v56 = v1[0xb];
      v57 = v1[0xc];
      v58 = v1[0xd];
      v59 = v1[0xe];
      v60._0_16_ = *(&mut v1[0xf] as *mut [u8; 16]);
      v61._0_16_ = *(&mut v1[0x11] as *mut [u8; 16]);
      v9._0_16_ = *(&mut v1[0x13] as *mut [u8; 16]);
      v13._0_16_ = *(&mut v1[0x15] as *mut [u8; 16]);
      v18 = v61._0_8_ ^ 0x8000000000000000;
      if 0 <= (v61._0_8_ as i64) {
        v18 = 2;
      }
      v5 = v17; // branch-flip
      if v18 != 0 {
        if v18 != 1 { // branch-flip
          v10 = &mut v9[8] as *mut *mut *mut u64;
          __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&mut v7,v61._8_8_,v9._0_8_,0);
          v3 = v67;
          __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v8,v67,v68);
          v6 = &mut v10;
          v70 = &mut v8 as *mut *mut *mut *mut u64;
          v69 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
          v71 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v11,0x10940ecb7,&mut v6);
          if v8 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v8,1);
          }
          if 1 <= (v7 as i64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v7,1);
          }
          v12._8_8_ = v64 as u64;
          v12._0_8_ = v11;
          v63 = v65;
        }
        else {
          __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v6,v9._0_8_,v62);
          v8 = &mut v6 as *mut *mut *mut *mut u64;
          v66 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v7,0x10940ec80,&mut v8);
          if v6 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v6,1);
          }
          v12._8_8_ = v67;
          v12._0_8_ = v7 as u64;
          v63 = v68;
        }
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,1) as *mut [u8; 16];
        if v16 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x18);
        }
        *v16 = dat_10910b97b;
        *(v16[1] as *mut u64) = dat_10910b98b;
        v63 = 0x18;
        v12._8_8_ = v16 as u64;
        v12._0_8_ = 0x18;
      }
      __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v8,v51,v52);
      __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v7,v54,v55);
      v6 = &mut v8 as *mut *mut *mut *mut u64;
      v69 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v70 = &mut v7;
      v71 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v72 = v12;
      v73 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v74 = &mut v13[8];
      v75 = __RNvXsg_NtCs8Mbv00yxnRz_4core3fmtbNtB5_7Display3fmt;
      v76 = &mut v13[9];
      v77 = __RNvXsg_NtCs8Mbv00yxnRz_4core3fmtbNtB5_7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v11,0x10940ed07,&mut v6);
      if v7 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v7,1);
      }
      if v8 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v8,1);
      }
      v18 = v65;
      v2 = v64;
      v17 = v11;
      if v65 <= ((v14 - v33) as u64) { // branch-flip
        v20 = v33;
        if v65 != 0 {
          /* kuna: unstructured goto to label_10542e79c */ panic!("kuna: unstructured goto to label_10542e79c");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v14,v33,v65,1,1);
// label_10542e79c:
        v20 = v33;
        memcpy((v32 + v33) as *mut (),v2,v18);
      }
      v33 = v20 + v18;
      if v17 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v17,1);
      }
      if v12._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._8_8_,v12._0_8_,1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v5);
      v1 = v19;
      if !(v19 != v21) {
        break;
      }
    }
    v19 = v21;
// label_10542e80c:
    v43 = v19;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCswNYa5su7Pa_12agent_skills5SkillENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&mut v15);
  a0[0x10] = v36;
  a0[0x11] = v37;
  a0[0x12] = v38;
  a0[0x13] = v39;
  a0[0x14] = v40;
  a0[0x15] = v41;
  a0[0x16] = v42;
  a0[8] = v29;
  a0[9] = v30;
  a0[10] = v31;
  a0[0xb] = v14;
  a0[0xc] = v32;
  a0[0xd] = v33;
  a0[0xe] = v34;
  a0[0xf] = v35;
  *a0 = v4;
  a0[1] = v22;
  a0[2] = v23;
  a0[3] = v24;
  a0[4] = v25;
  a0[5] = v26;
  a0[6] = v27;
  a0[7] = v28;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542e8ac; symbol: __RNvCswNYa5su7Pa_12agent_skills20merge_project_skills
// Demangled: agent_skills::merge_project_skills
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills20merge_project_skills(mut a0: *mut i64, mut a1: *mut i64) // return-dupe x4
{
  let mut v1: *mut (); // x21
  let mut v2: [u8; 16]; // q0 | stack - 0x58 | stack - 0x60 | stack - 0x90 | x0 | x1 | x8
  let mut v3: i64; // stack - 0xb0 | x9
  let mut v4: u8; // stack - 0x41
  let mut v5: [u8; 16]; // d0 | q0 | ram 0x1098b9bd0 | stack - 0x78 | stack - 0x80 | x21
  let mut v6: i64; // stack - 0x60 | x0 | x8
  let mut v7: *mut i64; // x0 | x23
  let mut v8: u64; // x20 | x22 | x24
  let mut v9: i64; // stack - 0xa8 | x0 | x23 | x9
  let mut v10: i64; // x1 | x22 | x24
  let mut v11: u64; // x1 | x22 | x24
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: i64; // q0 | stack - 0x78 | stack - 0xa8 | x9
  let mut v14: [u8; 16]; // q1 | ram 0x1098b9be0 | stack - 0x70 | stack - 0xa0
  let mut v15: [u8; 16]; // q1 | ram 0x1098b9be0 | stack - 0x70
  let mut v16: i64; // stack - 0x58 | x1
  
  v1 = a1[1] as *mut ();
  v8 = a1[2];
  v7 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v7[2] as *mut u8) != 0x1 { // branch-flip
    v12 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v16 = SUB168(v12,8);
    v6 = SUB168(v12,0);
    v7[1] = v16;
    *(&mut v7[2] as *mut u8) = 1;
  }
  else {
    v6 = *v7;
    v16 = v7[1];
  }
  *v7 = v6 + 1;
  v5._0_16_ = dat_1098b9bd0;
  v15._0_16_ = dat_1098b9be0;
  if v8 != 0 {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTRNtNtCshxvaOLs88l5_5alloc6string6StringuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0ECswNYa5su7Pa_12agent_skills(v5,v8,&mut v6,1);
    v9 = v1 as i64 + 0x28;
    v11 = v8;
    loop {
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapRNtNtCshxvaOLs88l5_5alloc6string6StringuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCswNYa5su7Pa_12agent_skills(v5,v9);
      v9 += 0xb8;
      v11 -= 1;
      if !(v11 != 0) {
        break;
      }
    }
  }
  v3 = v5._0_8_ as i64;
  v13 = v5._8_8_;
  v14._0_16_ = v15._0_16_;
  v2._8_8_ = v16;
  v2._0_8_ = v6;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCswNYa5su7Pa_12agent_skills5SkillE6retainNCNvBH_20merge_project_skillss_0EBH_(a0,&mut v3);
  v10 = *a1;
  v9 = a0[2];
  if v8 <= ((*a0 - v9) as u64) { // branch-flip
    if v8 != 0 {
      /* kuna: unstructured goto to label_10542e948 */ panic!("kuna: unstructured goto to label_10542e948");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(a0,v9,v8,8,0xb8);
    v9 = a0[2];
// label_10542e948:
    memcpy((a0[1] + v9 * 0xb8) as *mut (),v1,v8 * 0xb8);
  }
  a0[2] = v9 + v8;
  if v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v10 * 0xb8,8);
  }
  v9 = a1[3];
  v1 = a1[4] as *mut ();
  v8 = a1[5];
  v10 = a0[5];
  if v8 <= ((a0[3] - v10) as u64) { // branch-flip
    if v8 == 0 {
      /* kuna: unstructured goto to label_10542e9c0 */ panic!("kuna: unstructured goto to label_10542e9c0");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut a0[3],v10,v8,8,0x68);
    v10 = a0[5];
  }
  memcpy((a0[4] + v10 * 0x68) as *mut (),v1,v8 * 0x68);
// label_10542e9c0:
  v8 = v10 + v8;
  a0[5] = v8;
  if v9 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v9 * 0x68,8);
  }
  v11 = a0[2];
  v5._0_8_ = &mut v4;
  if 2 <= v11 { // branch-flip
    if 0x15 <= v11 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCswNYa5su7Pa_12agent_skills5SkillNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyNtNtB1G_6string6StringNvB11_15skill_file_pathE0INtNtB1G_3vec3VecBZ_EEB11_(a0[1],v11,v5);
      v9 = a0[4];
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCswNYa5su7Pa_12agent_skills5SkillNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyNtNtB23_6string6StringNvB1o_15skill_file_pathE0EB1o_(a0[1],v11,1,v5);
      v9 = a0[4];
    }
  }
  else {
    v9 = a0[4];
  }
  v5._0_8_ = &mut v4;
  if 2 <= v8 { // branch-flip
    if 0x15 <= v8 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCswNYa5su7Pa_12agent_skills16SkillLoadFailureNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyNtNtB1S_6string6StringNCNvB11_20merge_project_skillss0_0E0INtNtB1S_3vec3VecBZ_EEB11_(v9,v8,v5);
      v9 = v13;
      if v13 == 0 {
        return;
      }
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCswNYa5su7Pa_12agent_skills16SkillLoadFailureNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyNtNtB2f_6string6StringNCNCNvNtB1o_13global_skills26scan_skills_from_directory0s3_0E0EB1o_(v9,v8,1,v5);
      v9 = v13;
      if v13 == 0 {
        return;
      }
    }
  }
  else {
    v9 = v13;
    if v13 == 0 {
      return;
    }
  }
  v10 = v9 * 9 + 0x11;
  if v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3 + v9 * -8 + -8,v10,8);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542eb60; symbol: __RNvCswNYa5su7Pa_12agent_skills20validate_description
// Demangled: agent_skills::validate_description
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills20validate_description(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  if (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(),8) != 0 && (a2 != 0)) {
    if 0x401 <= a2 {
      *a0 = dat_1090fb8a0;
      a0[1] = dat_1090fb8a8;
      a0[2] = 0x10910b021;
      a0[3] = 0xb;
      return;
    }
    *a0 = 0xffffffffffffffff;
    return;
  }
  *a0 = 3;
  a0[1] = 0x10910b021;
  a0[2] = 0xb;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542ebe8; symbol: __RNvCswNYa5su7Pa_12agent_skills21is_land_request_skill
// Demangled: agent_skills::is_land_request_skill
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills21is_land_request_skill(mut a0: *mut ()) -> bool // return-dupe
{
  let mut v1: *mut i64; // x8
  
  v1 = *((a0 as i64 + 0x30) as *mut *mut i64);
  if *((a0 as i64 + 0x38) as *mut i64) != 0x11 { // branch-flip
    if *((a0 as i64 + 0x38) as *mut i64) != 0xb {
      return 0;
    }
    if *v1 != 0x6c2d70752d746573 || *((v1 as i64 + 3) as *mut i64) != 0x646e616c2d70752d {
      return 0;
    }
  }
  else if (*v1 != 0x6c2d65736f6f6863 || v1[1] != 0x6c696b732d646e61) || *(&mut v1[2] as *mut u8) != b'l' {
    return 0;
  }
  return *((a0 as i64 + 0x88) as *mut i64) == -0x8000000000000000;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542ec90; symbol: __RNvCswNYa5su7Pa_12agent_skills26entries_contain_skill_file
// Demangled: agent_skills::entries_contain_skill_file
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills26entries_contain_skill_file(mut a0: *mut (), mut a1: i64) -> u64
{
  let mut v1: *mut u64; // x20
  let mut v2: [u8; 16]; // x1:x0
  
  if a1 == 0 {
    return 0;
  }
  a1 *= 0x18;
  v1 = (a0 as i64 + 0x10) as *mut u64;
  loop {
    if v1[-2] == 0 {
      v2 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v1[-1] + 0x10,*v1);
      if (SUB168(v2,0) != core::ptr::null_mut__ && SUB168(v2,8) == 8 && (*SUB168(v2,0) == 0x646d2e4c4c494b53)) {
        return 1;
      }
    }
    v1 = &mut v1[3];
    a1 -= 0x18;
    if a1 == 0 {
      return 0;
    }
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542ed2c; symbol: __RNvCswNYa5su7Pa_12agent_skills29skill_file_path_for_directory
// Demangled: agent_skills::skill_file_path_for_directory
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills29skill_file_path_for_directory(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: *mut *mut u8; // stack - 0x48 | x22
  let mut v2: *mut *const (); // stack - 0x40 | x2 | x20
  let mut v3: *mut *mut u8; // stack - 0x48 | x22 | x8
  let mut v4: *mut u8; // stack - 0x58
  let mut v5: *mut *const (); // stack - 0x40 | x0 | x2 | x20 | x21 | x3
  let mut v6: u64; // stack - 0x50
  let mut v7: *mut *const (); // stack - 0x40 | x2 | x20
  let mut v8: i64; // stack - 0x38 | x3
  
  v4 = _SKILL_mdUsernameTag_name__deletedetachedattachedResponsefd_____1Split_Up_;
  v6 = 8;
  __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3new(&mut v3,_SKILL_mdUsernameTag_name__deletedetachedattachedResponsefd_____1Split_Up_,8,0,0x1098b9ec8);
  v2 = v7;
  v1 = v3;
  v5 = v7;
  if v3 != 0xfffffffffffffffe as *mut *mut u8 {
    if v3 == 0xffffffffffffffff as *mut *mut u8 {
      if v7 != core::ptr::null_mut__ {
        __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath4join(a0,a1,a2,v7,v8); // tail-call
        return;
      }
      /* kuna: unstructured goto to label_10542edb8 */ panic!("kuna: unstructured goto to label_10542edb8");
    }
    v3 = &mut v4;
    v7 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCswNYa5su7Pa_12agent_skills;
    v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(&mut v3) as i64;
    if v1 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
    }
  }
  v8 = v5 as i64;
// label_10542edb8:
  *a0 = 0xffffffffffffffff;
  a0[1] = v8;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542ee10; symbol: __RNvMCswNYa5su7Pa_12agent_skillsNtB2_9SkillPath8sort_key
// Demangled: <agent_skills::SkillPath>::sort_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCswNYa5su7Pa_12agent_skillsNtB2_9SkillPath8sort_key(mut a0: *mut u64, mut a1: *mut i64) // return-dupe x2
{
  let mut v1: *mut u64; // stack - 0x60 | x1 | x8
  let mut v2: u64; // d0 | stack - 0x78
  let mut v3: i64; // stack - 0x88 | x8
  let mut v4: u8; // stack - 0x41
  let mut v5: *mut (); // x0 | x22
  let mut v6: u64; // x23
  let mut v7: i64; // stack - 0x80 | x9
  let mut v8: u64; // q0 | stack - 0x70
  let mut v9: u64; // stack - 0x68 | x8
  let mut v10: *mut (); // stack - 0x58 | x21
  let mut v11: u64; // stack - 0x50 | x20
  
  if *a1 == 1 {
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&mut v1,a1[2],a1[3],0);
    if 0 <= (v11 as i64) { // branch-flip
      if v11 == 0 {
        *a0 = 0;
        a0[1] = 1;
        a0[2] = 0;
        if (v1 as i64) <= 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v1,1); // return-dupe
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = 1;
      v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,1) as *mut ();
      if v5 != core::ptr::null_mut__ {
        memcpy(v5,v10,v11);
        *a0 = v11;
        a0[1] = v5 as u64;
        a0[2] = v11;
        if (v1 as i64) <= 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v1,1);
        return;
      }
    }
    else {
      v6 = 0;
    }
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,v11) as *mut i64;
  }
  v3 = a1[2];
  v7 = a1[3];
  v2 = 0;
  v8 = 1;
  v11 = 0x60000020;
  v1 = &mut v2;
  v9 = 0;
  v10 = 0x1098b9fb0 as *mut ();
  if __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v3,&mut v1) == 0 {
    *a0 = v2;
    a0[1] = v8;
    a0[2] = v9;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b9c7,0x37,&mut v4,0x1098b9f00,0x1098b9fe0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542ef74; symbol: __RNvMs0_CswNYa5su7Pa_12agent_skillsNtB5_16SkillLoadFailure20skill_directory_name
// Demangled: <agent_skills::SkillLoadFailure>::skill_directory_name
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_CswNYa5su7Pa_12agent_skillsNtB5_16SkillLoadFailure20skill_directory_name(mut a0: *mut i64) -> *mut i64
{
  let mut v1: *mut i64; // stack - 0x40 | x0
  let mut v2: i64; // stack - 0x48 | x8
  let mut v3: i64; // stack - 0x38 | x0 | x1 | x20
  let mut v4: *mut i64; // stack - 0x40 | x0 | x19
  let mut v5: i64; // x1
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: *mut i64; // stack - 0x40 | x0 | x19
  let mut v8: i64; // stack - 0x38 | x20
  
  v3 = a0[2];
  v5 = a0[3];
  if *a0 != 1 { // branch-flip
    if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_name(v3,v5) == 0 {
      return core::ptr::null_mut__;
    }
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v2);
    v4 = v7;
    if v2 == 1 {
      return core::ptr::null_mut__;
    }
    v6 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(a0[2],a0[3]);
    if SUB168(v6,0) == 0 {
      return core::ptr::null_mut__;
    }
    if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_name(SUB168(v6,0),SUB168(v6,8)) == 0 {
      return core::ptr::null_mut__;
    }
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v2);
    v3 = v8;
    if v2 == 1 {
      return core::ptr::null_mut__;
    }
  }
  else {
    v6 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v3,v5);
    v3 = SUB168(v6,8);
    v4 = SUB168(v6,0);
    if v4 == core::ptr::null_mut__ {
      return core::ptr::null_mut__;
    }
    v6 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(a0[2],a0[3]);
    if SUB168(v6,0) == 0 {
      return core::ptr::null_mut__;
    }
    v7 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(SUB168(v6,0),SUB168(v6,8)) as *mut i64;
    if v7 == core::ptr::null_mut__ {
      return core::ptr::null_mut__;
    }
  }
  if v3 != 8 {
    return core::ptr::null_mut__;
  }
  v1 = core::ptr::null_mut__;
  if *v4 == 0x646d2e4c4c494b53 {
    v1 = v7;
  }
  return v1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542f080; symbol: __RNvMs1_CswNYa5su7Pa_12agent_skillsNtB5_14SkillLoadError18from_parse_failure
// Demangled: <agent_skills::SkillLoadError>::from_parse_failure
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_CswNYa5su7Pa_12agent_skillsNtB5_14SkillLoadError18from_parse_failure(mut a0: *mut i64, mut a1: *mut [u8; 16], mut a2: *mut i64, mut a3: u64) // return-dupe x6
{
  let mut v1: *mut u8; // x8
  let mut v2: *mut [u8; 16]; // x8
  let mut v3: u8; // b1 | b4 | ram 0x10774e810 | stack - 0x1c0
  let mut v4: u8; // h1 | h4 | ram 0x10774e811 | stack - 0x1bf
  let mut v5: u8; // ram 0x10774e812 | s1 | s4 | stack - 0x1be
  let mut v6: u8; // ram 0x10774e813 | s1 | s4 | stack - 0x1bd
  let mut v7: u8; // d1 | d4 | ram 0x10774e814 | stack - 0x1bc
  let mut v8: u8; // d1 | d4 | ram 0x10774e815 | stack - 0x1bb
  let mut v9: u8; // d1 | d4 | ram 0x10774e816 | stack - 0x1ba
  let mut v10: u8; // d1 | d4 | ram 0x10774e817 | stack - 0x1b9
  let mut v11: u8; // q1 | q4 | ram 0x10774e818 | stack - 0x1b8
  let mut v12: u8; // q1 | q4 | ram 0x10774e819 | stack - 0x1b7
  let mut v13: u8; // q1 | q4 | ram 0x10774e81a | stack - 0x1b6
  let mut v14: u8; // q1 | q4 | ram 0x10774e81b | stack - 0x1b5
  let mut v15: u8; // q1 | q4 | ram 0x10774e81c | stack - 0x1b4
  let mut v16: u8; // q1 | q4 | ram 0x10774e81d | stack - 0x1b3
  let mut v17: u8; // q1 | q4 | ram 0x10774e81e | stack - 0x1b2
  let mut v18: u8; // q1 | q4 | ram 0x10774e81f | stack - 0x1b1
  let mut v19: *mut i64; // d0 | stack - 0x1a8 | x1 | x23 | x8
  let mut v20: i64; // stack - 0x118 | x8
  let mut v21: *mut i64; // d0 | stack - 0x1a8 | stack - 0xf0 | x1 | x8
  let mut v22: [u8; 16]; // q1 | stack - 0x178 | stack - 0xc0
  let mut v23: i64; // d1 | stack - 0x108 | stack - 0x198 | x21 | x26 | x27
  let mut v24: u64; // x0 | x25
  let mut v25: i64; // q0 | q1 | stack - 0x100 | stack - 0x190 | stack - 0x208 | x0 | x22 | x26 | x27
  let mut v26: u64; // q0 | stack - 0x110 | stack - 0x1a0 | x28
  let mut v27: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v28: u8; // b0 | tmps1
  let mut v29: [u8; 16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  let mut v30: u8; // b0 | tmps1
  let mut v31: u8; // b0 | tmps1
  let mut v32: u8; // b0 | tmps1
  let mut v33: u8; // b0 | tmps1
  let mut v34: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v35: u8; // b0 | tmps1
  let mut v36: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v37: [u8; 16]; // h0 | q0
  let mut v38: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v39: [u8; 16]; // h0 | q0
  let mut v40: i16; // h0 | w2
  let mut v41: [u8; 16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x1f0 | tmpd1 | tmpq1 | tmps1
  let mut v42: [u8; 16]; // h0 | q0
  let mut v43: [u8; 16]; // d0 | h0 | q0 | q5 | s0 | stack - 0x1c0 | tmpd1 | tmpq1 | tmps1
  let mut v44: [u8; 16]; // h0 | q0 | q6 | stack - 0x1d0
  let mut v45: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v46: [u8; 16]; // h0 | q0
  let mut v47: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v48: [u8; 16]; // h0 | q0
  let mut v49: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v50: [u8; 16]; // q0 | s0
  let mut v51: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v52: [u8; 16]; // q0 | s0
  let mut v53: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v54: [u8; 16]; // q0 | s0
  let mut v55: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v56: [u8; 16]; // q0 | s0
  let mut v57: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v58: [u8; 16]; // q0 | s0
  let mut v59: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v60: [u8; 16]; // q0 | s0
  let mut v61: [u8; 16]; // d0 | q0
  let mut v62: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v63: [u8; 16]; // d0 | q0
  let mut v64: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v65: [u8; 16]; // d0 | q0
  let mut v66: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v67: [u8; 16]; // d0 | q0
  let mut v68: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v69: [u8; 16]; // d0 | q0
  let mut v70: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v71: [u8; 16]; // d0 | q0
  let mut v72: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v73: [u8; 16]; // d0 | q0
  let mut v74: [u8; 16]; // d0 | q0 | tmpd1
  let mut v75: [u8; 16]; // d0 | q0
  let mut v76: [u8; 16]; // d0 | q0 | tmpd1
  let mut v77: [u8; 16]; // d0 | q0
  let mut v78: [u8; 16]; // d0 | q0 | tmpd1
  let mut v79: [u8; 16]; // d0 | q0
  let mut v80: [u8; 16]; // d0 | q0 | tmpd1
  let mut v81: [u8; 16]; // d0 | q0
  let mut v82: [u8; 16]; // d0 | q0 | tmpd1
  let mut v83: [u8; 16]; // d0 | q0
  let mut v84: [u8; 16]; // d0 | q0 | tmpd1
  let mut v85: [u8; 16]; // q0 | tmpd2
  let mut v86: [u8; 16]; // q0 | tmpd2
  let mut v87: [u8; 16]; // q0 | tmpd2
  let mut v88: [u8; 16]; // q0 | tmpd2
  let mut v89: [u8; 16]; // q0 | tmpd2
  let mut v90: [u8; 16]; // q0 | tmpd2
  let mut v91: [u8; 16]; // d0 | q0 | tmpd1
  let mut v92: [u8; 16]; // d0 | q0 | tmpd1
  let mut v93: [u8; 16]; // d0 | q0 | tmpd1
  let mut v94: [u8; 16]; // d0 | q0 | tmpd1
  let mut v95: [u8; 16]; // d0 | q0 | tmpd1
  let mut v96: [u8; 16]; // d0 | q0 | tmpd1
  let mut v97: [u8; 16]; // q0 | tmpd2
  let mut v98: [u8; 16]; // q0 | tmpd2
  let mut v99: [u8; 16]; // q0 | tmpd2
  let mut v100: [u8; 16]; // q0 | tmpd2
  let mut v101: [u8; 16]; // q0 | tmpd2
  let mut v102: [u8; 16]; // q0 | tmpd2
  let mut v103: [u8; 16]; // d0 | q0 | tmpd1
  let mut v104: [u8; 16]; // d0 | q0 | tmpd1
  let mut v105: [u8; 16]; // d0 | q0 | tmpd1
  let mut v106: [u8; 16]; // d0 | q0 | tmpd1
  let mut v107: [u8; 16]; // d0 | q0 | tmpd1
  let mut v108: [u8; 16]; // d0 | q0 | tmpd1
  let mut v109: [u8; 16]; // q0 | tmpd2
  let mut v110: [u8; 16]; // q0 | tmpd2
  let mut v111: [u8; 16]; // q0 | tmpd2
  let mut v112: [u8; 16]; // q0 | tmpd2
  let mut v113: [u8; 16]; // q0 | tmpd2
  let mut v114: [u8; 16]; // q0 | tmpd2
  let mut v115: [u8; 16]; // d0 | q0 | tmpd1
  let mut v116: [u8; 16]; // d0 | q0 | tmpd1
  let mut v117: [u8; 16]; // d0 | q0 | tmpd1
  let mut v118: [u8; 16]; // d0 | q0 | tmpd1
  let mut v119: [u8; 16]; // d0 | q0 | tmpd1
  let mut v120: [u8; 16]; // d0 | q0 | tmpd1
  let mut v121: [u8; 16]; // q0 | tmpd2
  let mut v122: [u8; 16]; // q0 | tmpd2
  let mut v123: [u8; 16]; // q0 | tmpd2
  let mut v124: [u8; 16]; // q0 | tmpd2
  let mut v125: [u8; 16]; // q0 | tmpd2
  let mut v126: [u8; 16]; // q0 | tmpd2
  let mut v127: [u8; 16]; // b1 | q1
  let mut v128: [u8; 16]; // b1 | q1
  let mut v129: [u8; 16]; // b1 | q1
  let mut v130: u8; // d1
  let mut v131: u8; // q1
  let mut v132: i64; // q1
  let mut v133: u8; // q1
  let mut v134: u8; // q1
  let mut v135: u8; // q1
  let mut v136: u8; // q1
  let mut v137: u8; // q1
  let mut v138: u8; // q1
  let mut v139: u8; // q1
  let mut v140: u8; // b16 | stack - 0x200
  let mut v141: u8; // h16 | stack - 0x1ff
  let mut v142: u8; // s16 | stack - 0x1fe
  let mut v143: u8; // s16 | stack - 0x1fd
  let mut v144: u8; // d16 | stack - 0x1fc
  let mut v145: u8; // d16 | stack - 0x1fb
  let mut v146: u8; // d16 | stack - 0x1fa
  let mut v147: u8; // d16 | stack - 0x1f9
  let mut v148: u8; // q16 | stack - 0x1f8
  let mut v149: u8; // q16 | stack - 0x1f7
  let mut v150: u8; // q16 | stack - 0x1f6
  let mut v151: u8; // q16 | stack - 0x1f5
  let mut v152: u8; // q16 | stack - 0x1f4
  let mut v153: u8; // q16 | stack - 0x1f3
  let mut v154: u8; // q16 | stack - 0x1f2
  let mut v155: u8; // q16 | stack - 0x1f1
  let mut v156: u8; // b17 | stack - 0x220
  let mut v157: u8; // h17 | stack - 0x21f
  let mut v158: u8; // s17 | stack - 0x21e
  let mut v159: u8; // s17 | stack - 0x21d
  let mut v160: u8; // d17 | stack - 0x21c
  let mut v161: u8; // d17 | stack - 0x21b
  let mut v162: u8; // d17 | stack - 0x21a
  let mut v163: u8; // d17 | stack - 0x219
  let mut v164: u8; // q17 | stack - 0x218
  let mut v165: u8; // q17 | stack - 0x217
  let mut v166: u8; // q17 | stack - 0x216
  let mut v167: u8; // q17 | stack - 0x215
  let mut v168: u8; // q17 | stack - 0x214
  let mut v169: u8; // q17 | stack - 0x213
  let mut v170: u8; // q17 | stack - 0x212
  let mut v171: u8; // q17 | stack - 0x211
  let mut v172: u8; // b18 | stack - 0x230
  let mut v173: u8; // h18 | stack - 0x22f
  let mut v174: u8; // s18 | stack - 0x22e
  let mut v175: u8; // s18 | stack - 0x22d
  let mut v176: u8; // d18 | stack - 0x22c
  let mut v177: u8; // d18 | stack - 0x22b
  let mut v178: u8; // d18 | stack - 0x22a
  let mut v179: u8; // d18 | stack - 0x229
  let mut v180: u8; // q18 | stack - 0x228
  let mut v181: u8; // q18 | stack - 0x227
  let mut v182: u8; // q18 | stack - 0x226
  let mut v183: u8; // q18 | stack - 0x225
  let mut v184: u8; // q18 | stack - 0x224
  let mut v185: u8; // q18 | stack - 0x223
  let mut v186: u8; // q18 | stack - 0x222
  let mut v187: u8; // q18 | stack - 0x221
  let mut v188: u64; // q0 | stack - 0x1a0 | x2 | x24 | x28
  let mut v189: i64; // d1 | stack - 0x198 | x21
  let mut v190: i64; // q1 | stack - 0x190 | x0
  let mut v191: [u8; 16]; // q0 | stack - 0x188
  let mut v192: [u8; 16]; // q1 | stack - 0x178
  let mut v193: u64; // d0 | stack - 0x168
  let mut v194: u64; // q0 | stack - 0x160
  let mut v195: u64; // d1 | stack - 0x158
  let mut v196: u64; // q1 | stack - 0x150
  let mut v197: u64; // d0 | stack - 0x148
  let mut v198: u64; // q0 | stack - 0x140
  let mut v199: u64; // d1 | stack - 0x138
  let mut v200: u64; // q1 | stack - 0x130
  let mut v201: u64; // stack - 0x110 | x28
  let mut v202: i64; // d1 | stack - 0x108 | stack - 0x198 | x21
  let mut v203: i64; // q1 | stack - 0x100 | stack - 0x190 | stack - 0x208 | x0 | x22
  let mut v204: i64; // stack - 0xf8 | x9
  let mut v205: u64; // q0 | stack - 0x1a0 | stack - 0xe8 | x28
  let mut v206: i64; // d1 | stack - 0x198 | stack - 0xe0 | x21
  let mut v207: i64; // q1 | stack - 0x190 | stack - 0xd8 | x0 | x1
  let mut v208: [u8; 16]; // q0 | stack - 0x188 | stack - 0xd0
  let mut v209: u64; // d0 | stack - 0x168 | stack - 0xb0
  let mut v210: u64; // q0 | stack - 0x160 | stack - 0xa8
  let mut v211: u64; // d1 | stack - 0x158 | stack - 0xa0
  let mut v212: u64; // q1 | stack - 0x150 | stack - 0x98
  let mut v213: u64; // d0 | stack - 0x148 | stack - 0x90
  let mut v214: u64; // q0 | stack - 0x140 | stack - 0x88
  let mut v215: u64; // d1 | stack - 0x138 | stack - 0x80
  let mut v216: u64; // q1 | stack - 0x130 | stack - 0x78
  
  __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter(&mut v19);
  if v19 != 0xffffffffffffffff as *mut i64 { // branch-flip
    v209 = v193;
    v210 = v194;
    v211 = v195;
    v212 = v196;
    v213 = v197;
    v214 = v198;
    v215 = v199;
    v216 = v200;
    v21 = v19;
    v205 = v188;
    v206 = v189;
    v207 = v190;
    v208._0_16_ = v191._0_16_;
    v22._0_16_ = v192._0_16_;
    __RNvCswNYa5su7Pa_12agent_skills12skill_action(&mut v20,&mut v21);
    if v21 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v205,v21,1);
    }
    if v207 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v208._0_8_,v207,1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(v22);
    if v20 == 2 {
      v29._0_16_ = a1[1];
      *(&mut a0[1] as *mut [u8; 16]) = *a1;
      *(&mut a0[3] as *mut [u8; 16]) = v29._0_16_;
      *a0 = 3;
      if v201 != 2 {
        return;
      }
      /* kuna: unstructured goto to label_10542f564 */ panic!("kuna: unstructured goto to label_10542f564");
    }
    v25 = v203;
    v23 = v202;
    v26 = v201;
    if v20 != -1 {
      *a0 = v20;
      a0[1] = v201;
      a0[2] = v202;
      a0[3] = v203;
      a0[4] = v204;
      v25 = *((*a1 as i64 + 8) as *mut i64);
      v23 = *(a1[1] as *mut i64);
      v132 = *(&mut a1[1][8] as *mut i64);
      a0[5] = *(*a1 as *mut i64);
      a0[6] = v25;
      a0[7] = v23;
      a0[8] = v132;
      return;
    }
  }
  else {
    v25 = v190;
    v23 = v189;
    v26 = v188;
  }
  v18 = dat_10774e81f;
  v17 = dat_10774e81e;
  v16 = dat_10774e81d;
  v15 = dat_10774e81c;
  v14 = dat_10774e81b;
  v13 = dat_10774e81a;
  v12 = dat_10774e819;
  v11 = dat_10774e818;
  v10 = dat_10774e817;
  v9 = dat_10774e816;
  v8 = dat_10774e815;
  v7 = dat_10774e814;
  v6 = dat_10774e813;
  v5 = dat_10774e812;
  v4 = dat_10774e811;
  v3 = dat_10774e810;
  v203 = v25;
  v202 = v23;
  if a3 < 0xd {
    if (a3 != 0xc || (*a2 != 0x63612d61746c6564 || *(&mut a2[1] as *mut i32) != 0x6e6f6974)) {
      /* kuna: unstructured goto to label_10542f220 */ panic!("kuna: unstructured goto to label_10542f220");
    }
    /* kuna: unstructured goto to label_10542f544 */ panic!("kuna: unstructured goto to label_10542f544");
  }
  if a3 <= 0x1a {
    a3 += 1;
    loop {
      if *a2 == 0x63612d61746c6564 && *(&mut a2[1] as *mut i32) == 0x6e6f6974 {
        /* kuna: unstructured goto to label_10542f544 */ panic!("kuna: unstructured goto to label_10542f544");
      }
      a2 = (a2 as i64 + 1) as *mut i64;
      a3 -= 1;
      if !(0xd <= a3) {
        break;
      }
    }
    v29._0_16_ = a1[1];
    *(&mut a0[5] as *mut [u8; 16]) = *a1;
    *(&mut a0[7] as *mut [u8; 16]) = v29._0_16_;
    *a0 = 0;
    if v26 != 2 {
      return;
    }
    /* kuna: unstructured goto to label_10542f564 */ panic!("kuna: unstructured goto to label_10542f564");
  }
  v189 = 0x1090fb986;
  v190 = 0xb;
  v19 = a2;
  v188 = a3;
  if 0x4c <= a3 { // branch-flip
    v25 = 0;
    loop {
      v2 = (a2 as i64 + v25 + 0x20) as *mut [u8; 16];
      v156 = v2[-1][0];
      v157 = v2[-1][1];
      v158 = v2[-1][2];
      v159 = v2[-1][3];
      v160 = v2[-1][4];
      v161 = v2[-1][5];
      v162 = v2[-1][6];
      v163 = v2[-1][7];
      v164 = v2[-1][8];
      v165 = v2[-1][9];
      v166 = v2[-1][10];
      v167 = v2[-1][0xb];
      v168 = v2[-1][0xc];
      v169 = v2[-1][0xd];
      v170 = v2[-1][0xe];
      v171 = v2[-1][0xf];
      v130 = -(v2[-1][2] == b'n');
      v131 = -(v2[-1][3] == b'n');
      v133 = -(v2[-1][4] == b'n');
      v134 = -(v2[-1][5] == b'n');
      v135 = -(v2[-1][6] == b'n');
      v136 = -(v2[-1][7] == b'n');
      v137 = -(v2[-1][8] == b'n');
      v138 = -(v2[-1][9] == b'n');
      v139 = -(v2[-1][10] == b'n');
      v29[0] = -(v2[-2][0] == b'd') & -(v2[-2][0xb] == b'n');
      v29[1] = -(v2[-2][1] == b'd') & -(v2[-2][0xc] == b'n');
      v29[2] = -(v2[-2][2] == b'd') & -(v2[-2][0xd] == b'n');
      v29[3] = -(v2[-2][3] == b'd') & -(v2[-2][0xe] == b'n');
      v29[4] = -(v2[-2][4] == b'd') & -(v2[-2][0xf] == b'n');
      v29[5] = -(v2[-2][5] == b'd') & -(v2[-1][0] == b'n');
      v29[6] = -(v2[-2][6] == b'd') & -(v2[-1][1] == b'n');
      v29[7] = -(v2[-2][7] == b'd') & v130;
      v29[8] = -(v2[-2][8] == b'd') & v131;
      v29[9] = -(v2[-2][9] == b'd') & v133;
      v29[10] = -(v2[-2][10] == b'd') & v134;
      v29[0xb] = -(v2[-2][0xb] == b'd') & v135;
      v29[0xc] = -(v2[-2][0xc] == b'd') & v136;
      v29[0xd] = -(v2[-2][0xd] == b'd') & v137;
      v29[0xe] = -(v2[-2][0xe] == b'd') & v138;
      v29[0xf] = -(v2[-2][0xf] == b'd') & v139;
      v172 = v2[-1][0xb];
      v173 = v2[-1][0xc];
      v174 = v2[-1][0xd];
      v175 = v2[-1][0xe];
      v176 = v2[-1][0xf];
      v177 = (*v2)[0];
      v178 = (*v2)[1];
      v179 = (*v2)[2];
      v180 = (*v2)[3];
      v181 = (*v2)[4];
      v182 = (*v2)[5];
      v183 = (*v2)[6];
      v184 = (*v2)[7];
      v185 = (*v2)[8];
      v186 = (*v2)[9];
      v187 = (*v2)[10];
      v41._0_16_ = *v2;
      v43._0_16_ = v2[1];
      v140 = (*v2)[0xb];
      v141 = (*v2)[0xc];
      v142 = (*v2)[0xd];
      v143 = (*v2)[0xe];
      v144 = (*v2)[0xf];
      v145 = v2[1][0];
      v146 = v2[1][1];
      v147 = v2[1][2];
      v148 = v2[1][3];
      v149 = v2[1][4];
      v150 = v2[1][5];
      v151 = v2[1][6];
      v152 = v2[1][7];
      v153 = v2[1][8];
      v154 = v2[1][9];
      v155 = v2[1][10];
      v44._0_16_ = *(&mut v2[1][0xb] as *mut [u8; 16]);
      v128._1_15_ = SUB1615(ZEXT916(CONCAT18(v139,CONCAT17(v138,CONCAT16(v137,CONCAT15(v136,CONCAT14(v135,CONCAT13(v134,CONCAT12(v133,CONCAT11(v131,v130))))))))) << 0x38,1);
      v128[0] = NEON_umaxv(v29._0_16_,1);
      if SUB164(v128._0_16_,0) & 1 != 0 { // branch-flip
        v33 = v29[0] & v3;
        v45[1] = v29[1] & v4;
        v45[2] = v29[2] & v5;
        v45[3] = v29[3] & v6;
        v45[4] = v29[4] & v7;
        v45[5] = v29[5] & v8;
        v45[6] = v29[6] & v9;
        v45[7] = v29[7] & v10;
        v45[8] = v29[8] & v11;
        v45[9] = v29[9] & v12;
        v45[10] = v29[10] & v13;
        v45[0xb] = v29[0xb] & v14;
        v45[0xc] = v29[0xc] & v15;
        v45[0xd] = v29[0xd] & v16;
        v45[0xe] = v29[0xe] & v17;
        v45[0xf] = v29[0xf] & v18;
        v29._0_16_ = NEON_ext(v45._0_16_,v45._0_16_,8,1);
        v57._0_4_ = (v45[1] as u32) << 0x10;
        v57._5_11_ = SUB1611(v45._0_16_,5);
        v57[4] = v45[2];
        v70._7_9_ = SUB169(v45._0_16_,7);
        v70._0_6_ = SUB166(v57._0_16_,0);
        v70[6] = v45[3];
        v82._9_7_ = SUB167(v45._0_16_,9);
        v82._0_8_ = SUB168(v70._0_16_,0);
        v82[8] = v45[4];
        v95._11_5_ = SUB165(v45._0_16_,0xb);
        v95._0_10_ = SUB1610(v82._0_16_,0);
        v95[10] = v45[5];
        v107._13_3_ = SUB163(v45._0_16_,0xd);
        v107._0_12_ = SUB1612(v95._0_16_,0);
        v107[0xc] = v45[6];
        v119._0_14_ = SUB1614(v107._0_16_,0);
        v119[0xe] = v45[7];
        v119[0xf] = v45[0xf];
        v46._2_14_ = SUB1614(v119._0_16_,2);
        v46._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v33);
        v58._4_12_ = SUB1612(v119._0_16_,4);
        v58._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v46._0_16_,0));
        v69._6_10_ = SUB1610(v119._0_16_,6);
        v69._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v58._0_16_,0));
        v81._8_8_ = SUB168(v119._0_16_,8);
        v81._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v69._0_16_,0));
        v89._10_6_ = SUB166(v119._0_16_,10);
        v89._0_9_ = SUB169(v81._0_16_,0);
        v89[9] = SUB161(v29._0_16_,4);
        v101._12_4_ = SUB164(v119._0_16_,0xc);
        v101._0_11_ = SUB1611(v89._0_16_,0);
        v101[0xb] = SUB161(v29._0_16_,5);
        v113._14_2_ = SUB162(v119._0_16_,0xe);
        v113._0_13_ = SUB1613(v101._0_16_,0);
        v113[0xd] = SUB161(v29._0_16_,6);
        v125._0_15_ = SUB1615(v113._0_16_,0);
        v125[0xf] = SUB161(v29._0_16_,7);
        v24 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v25,v46._0_2_ + ((v58._0_4_ as u32) >> 0x10) as i16 + ((v69._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v81._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v45[4]) + CONCAT11(SUB161(v29._0_16_,5),v45[5]) + CONCAT11(SUB161(v29._0_16_,6),v45[6]) + SUB162(v125._0_16_,0xe),0);
      }
      else {
        v24 = 0;
      }
      v30 = -(v156 == b'd') & -(v172 == b'n') & v3;
      v38[1] = -(v157 == b'd') & -(v173 == b'n') & v4;
      v38[2] = -(v158 == b'd') & -(v174 == b'n') & v5;
      v38[3] = -(v159 == b'd') & -(v175 == b'n') & v6;
      v38[4] = -(v160 == b'd') & -(v176 == b'n') & v7;
      v38[5] = -(v161 == b'd') & -(v177 == b'n') & v8;
      v38[6] = -(v162 == b'd') & -(v178 == b'n') & v9;
      v38[7] = -(v163 == b'd') & -(v179 == b'n') & v10;
      v38[8] = -(v164 == b'd') & -(v180 == b'n') & v11;
      v38[9] = -(v165 == b'd') & -(v181 == b'n') & v12;
      v38[10] = -(v166 == b'd') & -(v182 == b'n') & v13;
      v38[0xb] = -(v167 == b'd') & -(v183 == b'n') & v14;
      v38[0xc] = -(v168 == b'd') & -(v184 == b'n') & v15;
      v38[0xd] = -(v169 == b'd') & -(v185 == b'n') & v16;
      v38[0xe] = -(v170 == b'd') & -(v186 == b'n') & v17;
      v38[0xf] = -(v171 == b'd') & -(v187 == b'n') & v18;
      v29._0_16_ = NEON_ext(v38._0_16_,v38._0_16_,8,1);
      v51._0_4_ = (v38[1] as u32) << 0x10;
      v51._5_11_ = SUB1611(v38._0_16_,5);
      v51[4] = v38[2];
      v64._7_9_ = SUB169(v38._0_16_,7);
      v64._0_6_ = SUB166(v51._0_16_,0);
      v64[6] = v38[3];
      v76._9_7_ = SUB167(v38._0_16_,9);
      v76._0_8_ = SUB168(v64._0_16_,0);
      v76[8] = v38[4];
      v92._11_5_ = SUB165(v38._0_16_,0xb);
      v92._0_10_ = SUB1610(v76._0_16_,0);
      v92[10] = v38[5];
      v104._13_3_ = SUB163(v38._0_16_,0xd);
      v104._0_12_ = SUB1612(v92._0_16_,0);
      v104[0xc] = v38[6];
      v116._0_14_ = SUB1614(v104._0_16_,0);
      v116[0xe] = v38[7];
      v116[0xf] = v38[0xf];
      v39._2_14_ = SUB1614(v116._0_16_,2);
      v39._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v30);
      v52._4_12_ = SUB1612(v116._0_16_,4);
      v52._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v39._0_16_,0));
      v63._6_10_ = SUB1610(v116._0_16_,6);
      v63._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v52._0_16_,0));
      v75._8_8_ = SUB168(v116._0_16_,8);
      v75._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v63._0_16_,0));
      v86._10_6_ = SUB166(v116._0_16_,10);
      v86._0_9_ = SUB169(v75._0_16_,0);
      v86[9] = SUB161(v29._0_16_,4);
      v98._12_4_ = SUB164(v116._0_16_,0xc);
      v98._0_11_ = SUB1611(v86._0_16_,0);
      v98[0xb] = SUB161(v29._0_16_,5);
      v110._14_2_ = SUB162(v116._0_16_,0xe);
      v110._0_13_ = SUB1613(v98._0_16_,0);
      v110[0xd] = SUB161(v29._0_16_,6);
      v122._0_15_ = SUB1615(v110._0_16_,0);
      v122[0xf] = SUB161(v29._0_16_,7);
      v40 = v39._0_2_ + ((v52._0_4_ as u32) >> 0x10) as i16 + ((v63._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v75._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v38[4]) + CONCAT11(SUB161(v29._0_16_,5),v38[5]) + CONCAT11(SUB161(v29._0_16_,6),v38[6]) + SUB162(v122._0_16_,0xe);
      if v40 != 0 {
        v24 = (v24 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v25 + 0x10,v40,v24)) as u64;
      }
      v31 = -(SUB161(v41._0_16_,0) == b'd') & -(v140 == b'n') & v3;
      v41[1] = -(SUB161(v41._0_16_,1) == b'd') & -(v141 == b'n') & v4;
      v41[2] = -(SUB161(v41._0_16_,2) == b'd') & -(v142 == b'n') & v5;
      v41[3] = -(SUB161(v41._0_16_,3) == b'd') & -(v143 == b'n') & v6;
      v41[4] = -(SUB161(v41._0_16_,4) == b'd') & -(v144 == b'n') & v7;
      v41[5] = -(SUB161(v41._0_16_,5) == b'd') & -(v145 == b'n') & v8;
      v41[6] = -(SUB161(v41._0_16_,6) == b'd') & -(v146 == b'n') & v9;
      v41[7] = -(SUB161(v41._0_16_,7) == b'd') & -(v147 == b'n') & v10;
      v41[8] = -(SUB161(v41._0_16_,8) == b'd') & -(v148 == b'n') & v11;
      v41[9] = -(SUB161(v41._0_16_,9) == b'd') & -(v149 == b'n') & v12;
      v41[10] = -(SUB161(v41._0_16_,10) == b'd') & -(v150 == b'n') & v13;
      v41[0xb] = -(SUB161(v41._0_16_,0xb) == b'd') & -(v151 == b'n') & v14;
      v41[0xc] = -(SUB161(v41._0_16_,0xc) == b'd') & -(v152 == b'n') & v15;
      v41[0xd] = -(SUB161(v41._0_16_,0xd) == b'd') & -(v153 == b'n') & v16;
      v41[0xe] = -(SUB161(v41._0_16_,0xe) == b'd') & -(v154 == b'n') & v17;
      v41[0xf] = -(SUB161(v41._0_16_,0xf) == b'd') & -(v155 == b'n') & v18;
      v29._0_16_ = NEON_ext(v41._0_16_,v41._0_16_,8,1);
      v53._0_4_ = (v41[1] as u32) << 0x10;
      v53._5_11_ = SUB1611(v41._0_16_,5);
      v53[4] = v41[2];
      v66._7_9_ = SUB169(v41._0_16_,7);
      v66._0_6_ = SUB166(v53._0_16_,0);
      v66[6] = v41[3];
      v78._9_7_ = SUB167(v41._0_16_,9);
      v78._0_8_ = SUB168(v66._0_16_,0);
      v78[8] = v41[4];
      v93._11_5_ = SUB165(v41._0_16_,0xb);
      v93._0_10_ = SUB1610(v78._0_16_,0);
      v93[10] = v41[5];
      v105._13_3_ = SUB163(v41._0_16_,0xd);
      v105._0_12_ = SUB1612(v93._0_16_,0);
      v105[0xc] = v41[6];
      v117._0_14_ = SUB1614(v105._0_16_,0);
      v117[0xe] = v41[7];
      v117[0xf] = v41[0xf];
      v42._2_14_ = SUB1614(v117._0_16_,2);
      v42._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v31);
      v54._4_12_ = SUB1612(v117._0_16_,4);
      v54._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v42._0_16_,0));
      v65._6_10_ = SUB1610(v117._0_16_,6);
      v65._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v54._0_16_,0));
      v77._8_8_ = SUB168(v117._0_16_,8);
      v77._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v65._0_16_,0));
      v87._10_6_ = SUB166(v117._0_16_,10);
      v87._0_9_ = SUB169(v77._0_16_,0);
      v87[9] = SUB161(v29._0_16_,4);
      v99._12_4_ = SUB164(v117._0_16_,0xc);
      v99._0_11_ = SUB1611(v87._0_16_,0);
      v99[0xb] = SUB161(v29._0_16_,5);
      v111._14_2_ = SUB162(v117._0_16_,0xe);
      v111._0_13_ = SUB1613(v99._0_16_,0);
      v111[0xd] = SUB161(v29._0_16_,6);
      v123._0_15_ = SUB1615(v111._0_16_,0);
      v123[0xf] = SUB161(v29._0_16_,7);
      v40 = v42._0_2_ + ((v54._0_4_ as u32) >> 0x10) as i16 + ((v65._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v77._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v41[4]) + CONCAT11(SUB161(v29._0_16_,5),v41[5]) + CONCAT11(SUB161(v29._0_16_,6),v41[6]) + SUB162(v123._0_16_,0xe);
      if v40 != 0 {
        v24 = (v24 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v25 + 0x20,v40,v24)) as u64;
      }
      v32 = -(SUB161(v43._0_16_,0) == b'd') & -(SUB161(v44._0_16_,0) == b'n') & v3;
      v43[1] = -(SUB161(v43._0_16_,1) == b'd') & -(SUB161(v44._0_16_,1) == b'n') & v4;
      v43[2] = -(SUB161(v43._0_16_,2) == b'd') & -(SUB161(v44._0_16_,2) == b'n') & v5;
      v43[3] = -(SUB161(v43._0_16_,3) == b'd') & -(SUB161(v44._0_16_,3) == b'n') & v6;
      v43[4] = -(SUB161(v43._0_16_,4) == b'd') & -(SUB161(v44._0_16_,4) == b'n') & v7;
      v43[5] = -(SUB161(v43._0_16_,5) == b'd') & -(SUB161(v44._0_16_,5) == b'n') & v8;
      v43[6] = -(SUB161(v43._0_16_,6) == b'd') & -(SUB161(v44._0_16_,6) == b'n') & v9;
      v43[7] = -(SUB161(v43._0_16_,7) == b'd') & -(SUB161(v44._0_16_,7) == b'n') & v10;
      v43[8] = -(SUB161(v43._0_16_,8) == b'd') & -(SUB161(v44._0_16_,8) == b'n') & v11;
      v43[9] = -(SUB161(v43._0_16_,9) == b'd') & -(SUB161(v44._0_16_,9) == b'n') & v12;
      v43[10] = -(SUB161(v43._0_16_,10) == b'd') & -(SUB161(v44._0_16_,10) == b'n') & v13;
      v43[0xb] = -(SUB161(v43._0_16_,0xb) == b'd') & -(SUB161(v44._0_16_,0xb) == b'n') & v14;
      v43[0xc] = -(SUB161(v43._0_16_,0xc) == b'd') & -(SUB161(v44._0_16_,0xc) == b'n') & v15;
      v43[0xd] = -(SUB161(v43._0_16_,0xd) == b'd') & -(SUB161(v44._0_16_,0xd) == b'n') & v16;
      v43[0xe] = -(SUB161(v43._0_16_,0xe) == b'd') & -(SUB161(v44._0_16_,0xe) == b'n') & v17;
      v43[0xf] = -(SUB161(v43._0_16_,0xf) == b'd') & -(SUB161(v44._0_16_,0xf) == b'n') & v18;
      v29._0_16_ = NEON_ext(v43._0_16_,v43._0_16_,8,1);
      v55._0_4_ = (v43[1] as u32) << 0x10;
      v55._5_11_ = SUB1611(v43._0_16_,5);
      v55[4] = v43[2];
      v68._7_9_ = SUB169(v43._0_16_,7);
      v68._0_6_ = SUB166(v55._0_16_,0);
      v68[6] = v43[3];
      v80._9_7_ = SUB167(v43._0_16_,9);
      v80._0_8_ = SUB168(v68._0_16_,0);
      v80[8] = v43[4];
      v94._11_5_ = SUB165(v43._0_16_,0xb);
      v94._0_10_ = SUB1610(v80._0_16_,0);
      v94[10] = v43[5];
      v106._13_3_ = SUB163(v43._0_16_,0xd);
      v106._0_12_ = SUB1612(v94._0_16_,0);
      v106[0xc] = v43[6];
      v118._0_14_ = SUB1614(v106._0_16_,0);
      v118[0xe] = v43[7];
      v118[0xf] = v43[0xf];
      v44._2_14_ = SUB1614(v118._0_16_,2);
      v44._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v32);
      v56._4_12_ = SUB1612(v118._0_16_,4);
      v56._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v44._0_16_,0));
      v67._6_10_ = SUB1610(v118._0_16_,6);
      v67._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v56._0_16_,0));
      v79._8_8_ = SUB168(v118._0_16_,8);
      v79._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v67._0_16_,0));
      v88._10_6_ = SUB166(v118._0_16_,10);
      v88._0_9_ = SUB169(v79._0_16_,0);
      v88[9] = SUB161(v29._0_16_,4);
      v100._12_4_ = SUB164(v118._0_16_,0xc);
      v100._0_11_ = SUB1611(v88._0_16_,0);
      v100[0xb] = SUB161(v29._0_16_,5);
      v112._14_2_ = SUB162(v118._0_16_,0xe);
      v112._0_13_ = SUB1613(v100._0_16_,0);
      v112[0xd] = SUB161(v29._0_16_,6);
      v124._0_15_ = SUB1615(v112._0_16_,0);
      v124[0xf] = SUB161(v29._0_16_,7);
      v40 = v44._0_2_ + ((v56._0_4_ as u32) >> 0x10) as i16 + ((v67._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v79._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v43[4]) + CONCAT11(SUB161(v29._0_16_,5),v43[5]) + CONCAT11(SUB161(v29._0_16_,6),v43[6]) + SUB162(v124._0_16_,0xe);
      if v40 != 0 {
        v24 = (v24 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v25 + 0x30,v40,v24)) as u64;
      }
      v23 = v25 + 0x40;
      if !((v25 + 0x8b < a3 && (v25 = v25 + 0x40, v23 = v25, v24 & 1 == 0))) {
        break;
      }
    }
  }
  else {
    v24 = 0;
    v23 = 0;
  }
  v18 = dat_10774e81f;
  v17 = dat_10774e81e;
  v16 = dat_10774e81d;
  v15 = dat_10774e81c;
  v14 = dat_10774e81b;
  v13 = dat_10774e81a;
  v12 = dat_10774e819;
  v11 = dat_10774e818;
  v10 = dat_10774e817;
  v9 = dat_10774e816;
  v8 = dat_10774e815;
  v7 = dat_10774e814;
  v6 = dat_10774e813;
  v5 = dat_10774e812;
  v4 = dat_10774e811;
  v3 = dat_10774e810;
  if (v24 & 1 == 0 && (v23 + 0x1b < a3)) {
    loop {
      v1 = (a2 as i64 + v23) as *mut u8;
      v27[0] = -(*v1 == b'd') & -(v1[0xb] == b'n');
      v27[1] = -(v1[1] == b'd') & -(v1[0xc] == b'n');
      v27[2] = -(v1[2] == b'd') & -(v1[0xd] == b'n');
      v27[3] = -(v1[3] == b'd') & -(v1[0xe] == b'n');
      v27[4] = -(v1[4] == b'd') & -(v1[0xf] == b'n');
      v27[5] = -(v1[5] == b'd') & -(v1[0x10] == b'n');
      v27[6] = -(v1[6] == b'd') & -(v1[0x11] == b'n');
      v27[7] = -(v1[7] == b'd') & -(v1[0x12] == b'n');
      v27[8] = -(v1[8] == b'd') & -(v1[0x13] == b'n');
      v27[9] = -(v1[9] == b'd') & -(v1[0x14] == b'n');
      v27[10] = -(v1[10] == b'd') & -(v1[0x15] == b'n');
      v27[0xb] = -(v1[0xb] == b'd') & -(v1[0x16] == b'n');
      v27[0xc] = -(v1[0xc] == b'd') & -(v1[0x17] == b'n');
      v27[0xd] = -(v1[0xd] == b'd') & -(v1[0x18] == b'n');
      v27[0xe] = -(v1[0xe] == b'd') & -(v1[0x19] == b'n');
      v27[0xf] = -(v1[0xf] == b'd') & -(v1[0x1a] == b'n');
      v127._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x1a] == b'n'),CONCAT17(-(v1[0x19] == b'n'),CONCAT16(-(v1[0x18] == b'n'),CONCAT15(-(v1[0x17] == b'n'),CONCAT14(-(v1[0x16] == b'n'),CONCAT13(-(v1[0x15] == b'n'),CONCAT12(-(v1[0x14] == b'n'),CONCAT11(-(v1[0x13] == b'n'),-(v1[0x12] == b'n')))))))))) << 0x38,1);
      v127[0] = NEON_umaxv(v27._0_16_,1);
      if SUB164(v127._0_16_,0) & 1 != 0 { // branch-flip
        v28 = v27[0] & v3;
        v36[1] = v27[1] & v4;
        v36[2] = v27[2] & v5;
        v36[3] = v27[3] & v6;
        v36[4] = v27[4] & v7;
        v36[5] = v27[5] & v8;
        v36[6] = v27[6] & v9;
        v36[7] = v27[7] & v10;
        v36[8] = v27[8] & v11;
        v36[9] = v27[9] & v12;
        v36[10] = v27[10] & v13;
        v36[0xb] = v27[0xb] & v14;
        v36[0xc] = v27[0xc] & v15;
        v36[0xd] = v27[0xd] & v16;
        v36[0xe] = v27[0xe] & v17;
        v36[0xf] = v27[0xf] & v18;
        v29._0_16_ = NEON_ext(v36._0_16_,v36._0_16_,8,1);
        v49._0_4_ = (v36[1] as u32) << 0x10;
        v49._5_11_ = SUB1611(v36._0_16_,5);
        v49[4] = v36[2];
        v62._7_9_ = SUB169(v36._0_16_,7);
        v62._0_6_ = SUB166(v49._0_16_,0);
        v62[6] = v36[3];
        v74._9_7_ = SUB167(v36._0_16_,9);
        v74._0_8_ = SUB168(v62._0_16_,0);
        v74[8] = v36[4];
        v91._11_5_ = SUB165(v36._0_16_,0xb);
        v91._0_10_ = SUB1610(v74._0_16_,0);
        v91[10] = v36[5];
        v103._13_3_ = SUB163(v36._0_16_,0xd);
        v103._0_12_ = SUB1612(v91._0_16_,0);
        v103[0xc] = v36[6];
        v115._0_14_ = SUB1614(v103._0_16_,0);
        v115[0xe] = v36[7];
        v115[0xf] = v36[0xf];
        v37._2_14_ = SUB1614(v115._0_16_,2);
        v37._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v28);
        v50._4_12_ = SUB1612(v115._0_16_,4);
        v50._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v37._0_16_,0));
        v61._6_10_ = SUB1610(v115._0_16_,6);
        v61._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v50._0_16_,0));
        v73._8_8_ = SUB168(v115._0_16_,8);
        v73._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v61._0_16_,0));
        v85._10_6_ = SUB166(v115._0_16_,10);
        v85._0_9_ = SUB169(v73._0_16_,0);
        v85[9] = SUB161(v29._0_16_,4);
        v97._12_4_ = SUB164(v115._0_16_,0xc);
        v97._0_11_ = SUB1611(v85._0_16_,0);
        v97[0xb] = SUB161(v29._0_16_,5);
        v109._14_2_ = SUB162(v115._0_16_,0xe);
        v109._0_13_ = SUB1613(v97._0_16_,0);
        v109[0xd] = SUB161(v29._0_16_,6);
        v121._0_15_ = SUB1615(v109._0_16_,0);
        v121[0xf] = SUB161(v29._0_16_,7);
        v24 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v23,v37._0_2_ + ((v50._0_4_ as u32) >> 0x10) as i16 + ((v61._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v73._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v36[4]) + CONCAT11(SUB161(v29._0_16_,5),v36[5]) + CONCAT11(SUB161(v29._0_16_,6),v36[6]) + SUB162(v121._0_16_,0xe),0);
      }
      else {
        v24 = 0;
      }
      if !((v23 + 0x2b < a3 && (v23 = v23 + 0x10, v24 & 1 == 0))) {
        break;
      }
    }
  }
  v1 = (a2 as i64 + (a3 - 0x1b)) as *mut u8;
  v34[0] = -(*v1 == b'd') & -(v1[0xb] == b'n');
  v34[1] = -(v1[1] == b'd') & -(v1[0xc] == b'n');
  v34[2] = -(v1[2] == b'd') & -(v1[0xd] == b'n');
  v34[3] = -(v1[3] == b'd') & -(v1[0xe] == b'n');
  v34[4] = -(v1[4] == b'd') & -(v1[0xf] == b'n');
  v34[5] = -(v1[5] == b'd') & -(v1[0x10] == b'n');
  v34[6] = -(v1[6] == b'd') & -(v1[0x11] == b'n');
  v34[7] = -(v1[7] == b'd') & -(v1[0x12] == b'n');
  v34[8] = -(v1[8] == b'd') & -(v1[0x13] == b'n');
  v34[9] = -(v1[9] == b'd') & -(v1[0x14] == b'n');
  v34[10] = -(v1[10] == b'd') & -(v1[0x15] == b'n');
  v34[0xb] = -(v1[0xb] == b'd') & -(v1[0x16] == b'n');
  v34[0xc] = -(v1[0xc] == b'd') & -(v1[0x17] == b'n');
  v34[0xd] = -(v1[0xd] == b'd') & -(v1[0x18] == b'n');
  v34[0xe] = -(v1[0xe] == b'd') & -(v1[0x19] == b'n');
  v34[0xf] = -(v1[0xf] == b'd') & -(v1[0x1a] == b'n');
  v129._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x1a] == b'n'),CONCAT17(-(v1[0x19] == b'n'),CONCAT16(-(v1[0x18] == b'n'),CONCAT15(-(v1[0x17] == b'n'),CONCAT14(-(v1[0x16] == b'n'),CONCAT13(-(v1[0x15] == b'n'),CONCAT12(-(v1[0x14] == b'n'),CONCAT11(-(v1[0x13] == b'n'),-(v1[0x12] == b'n')))))))))) << 0x38,1);
  v129[0] = NEON_umaxv(v34._0_16_,1);
  if SUB164(v129._0_16_,0) & 1 != 0 { // branch-flip
    v35 = v34[0] & dat_10774e810;
    v47[1] = v34[1] & dat_10774e811;
    v47[2] = v34[2] & dat_10774e812;
    v47[3] = v34[3] & dat_10774e813;
    v47[4] = v34[4] & dat_10774e814;
    v47[5] = v34[5] & dat_10774e815;
    v47[6] = v34[6] & dat_10774e816;
    v47[7] = v34[7] & dat_10774e817;
    v47[8] = v34[8] & dat_10774e818;
    v47[9] = v34[9] & dat_10774e819;
    v47[10] = v34[10] & dat_10774e81a;
    v47[0xb] = v34[0xb] & dat_10774e81b;
    v47[0xc] = v34[0xc] & dat_10774e81c;
    v47[0xd] = v34[0xd] & dat_10774e81d;
    v47[0xe] = v34[0xe] & dat_10774e81e;
    v47[0xf] = v34[0xf] & dat_10774e81f;
    v29._0_16_ = NEON_ext(v47._0_16_,v47._0_16_,8,1);
    v59._0_4_ = (v47[1] as u32) << 0x10;
    v59._5_11_ = SUB1611(v47._0_16_,5);
    v59[4] = v47[2];
    v72._7_9_ = SUB169(v47._0_16_,7);
    v72._0_6_ = SUB166(v59._0_16_,0);
    v72[6] = v47[3];
    v84._9_7_ = SUB167(v47._0_16_,9);
    v84._0_8_ = SUB168(v72._0_16_,0);
    v84[8] = v47[4];
    v96._11_5_ = SUB165(v47._0_16_,0xb);
    v96._0_10_ = SUB1610(v84._0_16_,0);
    v96[10] = v47[5];
    v108._13_3_ = SUB163(v47._0_16_,0xd);
    v108._0_12_ = SUB1612(v96._0_16_,0);
    v108[0xc] = v47[6];
    v120._0_14_ = SUB1614(v108._0_16_,0);
    v120[0xe] = v47[7];
    v120[0xf] = v47[0xf];
    v48._2_14_ = SUB1614(v120._0_16_,2);
    v48._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v35);
    v60._4_12_ = SUB1612(v120._0_16_,4);
    v60._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v48._0_16_,0));
    v71._6_10_ = SUB1610(v120._0_16_,6);
    v71._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v60._0_16_,0));
    v83._8_8_ = SUB168(v120._0_16_,8);
    v83._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v71._0_16_,0));
    v90._10_6_ = SUB166(v120._0_16_,10);
    v90._0_9_ = SUB169(v83._0_16_,0);
    v90[9] = SUB161(v29._0_16_,4);
    v102._12_4_ = SUB164(v120._0_16_,0xc);
    v102._0_11_ = SUB1611(v90._0_16_,0);
    v102[0xb] = SUB161(v29._0_16_,5);
    v114._14_2_ = SUB162(v120._0_16_,0xe);
    v114._0_13_ = SUB1613(v102._0_16_,0);
    v114[0xd] = SUB161(v29._0_16_,6);
    v126._0_15_ = SUB1615(v114._0_16_,0);
    v126[0xf] = SUB161(v29._0_16_,7);
    if (v24 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,a3 - 0x1b,v48._0_2_ + ((v60._0_4_ as u32) >> 0x10) as i16 + ((v71._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v83._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v47[4]) + CONCAT11(SUB161(v29._0_16_,5),v47[5]) + CONCAT11(SUB161(v29._0_16_,6),v47[6]) + SUB162(v126._0_16_,0xe),v24)) & 1 == 0 {
      /* kuna: unstructured goto to label_10542f220 */ panic!("kuna: unstructured goto to label_10542f220");
    }
  }
  else if v24 & 1 == 0 {
// label_10542f220:
    v29._0_16_ = a1[1];
    *(&mut a0[5] as *mut [u8; 16]) = *a1;
    *(&mut a0[7] as *mut [u8; 16]) = v29._0_16_;
    *a0 = 0;
    if v26 != 2 {
      return;
    }
    /* kuna: unstructured goto to label_10542f564 */ panic!("kuna: unstructured goto to label_10542f564");
  }
// label_10542f544:
  v29._0_16_ = a1[1];
  *(&mut a0[1] as *mut [u8; 16]) = *a1;
  *(&mut a0[3] as *mut [u8; 16]) = v29._0_16_;
  *a0 = 3;
  if v26 != 2 {
    return;
  }
// label_10542f564:
  if v202 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v203,v202,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10542f5d0; symbol: __RNvMs2_CswNYa5su7Pa_12agent_skillsNtB5_5Skill6render
// Demangled: <agent_skills::Skill>::render
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CswNYa5su7Pa_12agent_skillsNtB5_5Skill6render(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: *mut *const (); // stack - 0x90 | x20 | x23 | x27
  let mut v2: *mut (); // stack - 0x78 | x22 | x25
  let mut v3: *mut *mut *mut *mut u64; // stack - 0x70 | x24
  let mut v4: *mut *mut *mut *mut u64; // stack - 0x80 | x1 | x22 | x8
  let mut v5: *mut *mut *mut *mut u64; // stack - 0x98 | x1 | x24 | x8
  let mut v6: i64; // d0 | stack - 0xc0 | x8
  let mut v7: *mut *mut *mut *mut u64; // stack - 0xa8
  let mut v8: *mut *mut u64; // stack - 0xd0 | x9
  let mut v9: u8; // stack - 0x61
  let mut v10: u64; // stack - 0x88 | x21 | x25 | x26 | x8 | x9
  let mut v11: *mut *mut *mut *mut u64; // stack - 0x70 | stack - 0x80 | x22 | x23
  let mut v12: i64; // stack - 0xb0 | x22 | x24 | x26
  let mut v13: *mut *mut *mut *mut u64; // stack - 0x70 | x22 | x23
  let mut v14: *mut *mut *mut *mut u64; // stack - 0x98 | x24
  let mut v15: u64; // stack - 0x88 | x26
  let mut v16: u64; // x27
  let mut v17: *mut (); // stack - 0x78 | x0 | x19 | x28
  let mut v18: u64; // stack - 0x90 | stack - 0xd8 | x21
  let mut v19: u64; // stack - 0xc8 | x8
  let mut v20: i64; // q0 | stack - 0xb8 | x8
  let mut v21: i64; // stack - 0xb0 | x22 | x24 | x26 | x28 | x8
  let mut v22: *mut *const (); // stack - 0xa0
  let mut v23: *mut *const (); // stack - 0x90 | x20 | x21 | x23 | x27
  let mut v24: u64; // stack - 0x88 | x21 | x25 | x26
  let mut v25: *mut (); // stack - 0x78 | x22 | x25 | x28
  let mut v26: *mut *mut *mut *mut u64; // stack - 0x70 | x22 | x23 | x24
  
  v10 = *((a1 as i64 + 0x88) as *mut u64) ^ 0x8000000000000000;
  if 0 <= (*((a1 as i64 + 0x88) as *mut u64) as i64) {
    v10 = 2;
  }
  if v10 != 0 { // branch-flip
    if v10 != 1 { // branch-flip
      v5 = core::ptr::null_mut__;
      v23 = 0x1 as *mut *const ();
      v26 = 0x60000020 as *mut *mut *mut *mut u64;
      v4 = &mut v5 as *mut *mut *mut *mut u64;
      v24 = 0;
      v25 = 0x1098b9fb0 as *mut ();
      if __RNvXs0_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeLabelNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1 as i64 + 0xa0,&mut v4) != 0 {
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b9c7,0x37,&mut v9,0x1098b9f00,0x1098b9fe0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v15 = v24;
      v18 = v23;
      v14 = v5;
      __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&mut v4,*((a1 as i64 + 0x90) as *mut u64),*((a1 as i64 + 0x98) as *mut u64),0);
      v11 = v26;
      if 0 <= (v26 as i64) {
        /* kuna: unstructured goto to label_10542f6c0 */ panic!("kuna: unstructured goto to label_10542f6c0");
      }
      v16 = 0;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v11);
// label_10542f6c0:
        v2 = v25;
        if v11 == core::ptr::null_mut__ {
          v17 = 0x1 as *mut ();
          if (v4 as i64) <= 0 {
            /* kuna: unstructured goto to label_10542f70c */ panic!("kuna: unstructured goto to label_10542f70c");
          }
          /* kuna: unstructured goto to label_10542f700 */ panic!("kuna: unstructured goto to label_10542f700");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = 1;
        v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,1) as *mut ();
        if !(v17 == core::ptr::null_mut__) {
          break;
        }
      }
      memcpy(v17,v2,v11 as u64);
      if 1 <= (v4 as i64) {
// label_10542f700:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v4,1);
      }
// label_10542f70c:
      v8 = 0x10910b9a9 as *mut *mut u64;
      v19 = 7;
      v13 = v11;
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,a1 as i64 + 0x90);
      v14 = 0xffffffffffffffff as *mut *mut *mut *mut u64;
      v8 = 0x10910b9a3 as *mut *mut u64;
      v19 = 6;
      v11 = v4;
      v13 = v26;
      v17 = v25;
    }
  }
  else {
    v11 = 0xffffffffffffffff as *mut *mut *mut *mut u64;
    v19 = 7;
    v14 = 0xffffffffffffffff as *mut *mut *mut *mut u64;
    v8 = 0x10910b99c as *mut *mut u64;
  }
  __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v4,*((a1 as i64 + 0x30) as *mut u64),*((a1 as i64 + 0x38) as *mut u64));
  v23 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v5 = &mut v4 as *mut *mut *mut *mut u64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v6,0x10940edb4,&mut v5);
  if v4 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
  }
  if v14 != 0xffffffffffffffff as *mut *mut *mut *mut u64 { // branch-flip
    __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v4,v18,v15);
    v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v7 = &mut v4 as *mut *mut *mut *mut u64;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10940edd0,&mut v7);
    if v4 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
    }
    v10 = v24;
    v1 = v23;
    if v24 <= ((v6 - v21) as u64) { // branch-flip
      if v24 != 0 {
        /* kuna: unstructured goto to label_10542f7d0 */ panic!("kuna: unstructured goto to label_10542f7d0");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v21,v24,1,1);
// label_10542f7d0:
      memcpy((v20 + v21) as *mut (),v1,v10);
    }
    v12 = v21 + v10;
    v21 = v12;
    if v5 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
    }
    if v14 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v14,1);
    }
  }
  else {
    v12 = v21;
  }
  v5 = &mut v8 as *mut *mut *mut u64;
  v23 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v4,0x10940edea,&mut v5);
  v3 = v26;
  v2 = v25;
  if v26 <= ((v6 - v12) as *mut *mut *mut *mut u64) { // branch-flip
    if v26 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10542f860 */ panic!("kuna: unstructured goto to label_10542f860");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v12,v26,1,1);
    v12 = v21;
// label_10542f860:
    memcpy((v20 + v12) as *mut (),v2,v3 as u64);
  }
  v12 += v3 as i64;
  v21 = v12;
  if v4 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v4,1);
  }
  if v11 != 0xffffffffffffffff as *mut *mut *mut *mut u64 {
    __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v4,v17,v13);
    v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v7 = &mut v4 as *mut *mut *mut *mut u64;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10940ee00,&mut v7);
    if v4 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
    }
    v10 = v24;
    v1 = v23;
    if v24 <= ((v6 - v12) as u64) { // branch-flip
      if v24 != 0 {
        /* kuna: unstructured goto to label_10542f8f0 */ panic!("kuna: unstructured goto to label_10542f8f0");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v12,v24,1,1);
      v12 = v21;
// label_10542f8f0:
      memcpy((v20 + v12) as *mut (),v1,v10);
    }
    v21 = v12 + v10;
    if v5 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
    }
    if v11 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v11,1);
    }
  }
  __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v4,*((a1 as i64 + 0x60) as *mut u64),*((a1 as i64 + 0x68) as *mut u64));
  v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v7 = &mut v4 as *mut *mut *mut *mut u64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10940ee20,&mut v7);
  if v4 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
  }
  v10 = v24;
  v1 = v23;
  if v24 <= ((v6 - v21) as u64) { // branch-flip
    v12 = v21;
    if v24 == 0 {
      /* kuna: unstructured goto to label_10542f9a0 */ panic!("kuna: unstructured goto to label_10542f9a0");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v21,v24,1,1);
  }
  v12 = v21;
  memcpy((v20 + v21) as *mut (),v1,v10);
// label_10542f9a0:
  v21 = v12 + v10;
  if v5 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
  }
  *a0 = v6;
  a0[1] = v20;
  a0[2] = v21;
  return;
}

