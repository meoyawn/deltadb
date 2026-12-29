// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::JoinThreadFailure>::error_report
// Address: 0x100c6760c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_Cs8hsSsqM5tuH_9delta_appNtB4_17JoinThreadFailure12error_report(mut a0: [u8; 16], mut a1: *mut *mut *mut *mut *mut *mut *mut u64, mut a2: *mut *mut *mut *mut *mut *mut *mut u64, mut a3: *mut *mut *mut *mut *mut *mut *mut u64, mut a4: *mut i64, mut a5: u64) // return-dupe x3, return-dupe x2, return-dupe
{
  let mut v1: u8; // stack - 0x1a0 | w20
  let mut v2: u8; // w8
  let mut v3: [u8; 16]; // q0 | stack - 0x1d0 | stack - 0x60
  let mut v4: *mut *mut *mut *mut *mut *mut u64; // sp | x8
  let mut v5: *mut *mut *mut *mut *mut *mut u64; // sp | x8
  let mut v6: [*mut *mut *mut *mut *mut *mut u64; 2]; // stack - 0x1f0
  let mut v7: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x190 | x8
  let mut v8: [u64; 238]; // stack - 0x1960
  let mut v9: *mut *mut *mut *mut *mut *mut u64; // sp
  let mut v10: *mut *mut *mut *mut *mut *mut u64; // sp | x8
  let mut v11: *mut *mut *mut *mut *mut *mut u64; // sp | x8
  let mut v12: *mut *mut *mut *mut *mut *mut u64; // sp | x8
  let mut v13: *mut *mut *mut *mut *mut *mut u64; // sp | x8
  let mut v14: *mut *mut *mut *mut *mut *mut u64; // sp | x8
  let mut v15: bool; // tmpzr | zr
  let mut v16: *mut *mut *mut *mut u64; // tmp_ldxn | x9
  let mut v17: i64; // tmp_ldxn | x8
  let mut v18: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x198 | x0 | x1 | x19 | x24 | x8
  let mut v19: *mut u64; // x0 | x1 | x24 | x26
  let mut v20: *mut u64; // x0
  let mut v21: u64; // d1 | x1
  let mut v22: *mut *mut *mut *mut *mut *mut *mut u64; // sp | stack - 0x190 | stack - 0x198 | x0 | x19 | x24 | x8
  let mut v23: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1c8 | stack - 0x50 | x8 | x9
  let mut v24: *mut *mut *mut *mut *mut *mut u64; // d1 | sp | x25 | x8
  let mut v25: *mut *mut *mut *mut *mut *mut *mut u64; // x9
  let mut v26: *mut *mut *mut *mut *mut u64; // x9
  let mut v27: *mut *mut *mut *mut *mut *mut u64; // q1 | sp | x26 | x9
  let mut v28: *mut [u8; 16]; // stack - 0x1a0 | x0 | x20 | x26
  let mut v29: *mut *mut *mut *mut *mut *mut *mut u64; // x2 | x21
  let mut v30: *mut *mut *mut *mut *mut *mut *mut u64; // x22
  let mut v31: *mut i64; // x23 | x3
  let mut v32: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x198 | x0 | x19 | x24 | x8
  let mut v33: *mut [u8; 16]; // x25
  let mut v34: *mut [u8; 16]; // x26
  let mut v35: *mut *mut *mut *mut *mut *mut u64; // x27
  let mut v36: *mut *mut *mut *mut *mut *mut u64; // x28
  let mut v37: i64; // x28
  let mut v38: *mut *mut *mut *mut *mut *mut *mut u64; // x29
  let mut v39: [u8; 16]; // q1
  let mut v40: u64; // q1
  let mut v41: u64; // d2
  let mut v42: [u8; 16]; // q2
  let mut v43: u64; // q2
  let mut v44: [u8; 16]; // q4
  let mut v45: i64; // d8
  let mut v46: [u8; 16]; // q0 | x1:x0
  let mut v47: u64; // stack - 0x11f0
  let mut v48: *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d8
  let mut v49: u64; // stack - 0x1d0
  let mut v50: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1c8 | x8
  let mut v51: i64; // stack - 0xe0 | x8
  let mut v52: i64; // stack - 0xd8 | x8
  let mut v53: i64; // stack - 0xd0 | x22
  let mut v54: [u8; 32]; // d0 | q0 | stack - 0x60
  
  v9 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v1 = *(&mut a2[1] as *mut u8);
  v28 = (v1 as u64) as *mut [u8; 16];
  v2 = v1 - 10;
  v15 = v1 == 9;
  if v1 <= 9 {
    v2 = 5;
  }
  v22 = (v2 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
  v25 = 0x1078063c8 as *mut *mut *mut *mut *mut *mut *mut u64;
  v24 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v27 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v10 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v11 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v12 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v4 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v13 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v14 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v5 = v6 as *mut *mut *mut *mut *mut *mut u64;
  v18 = a1;
  v23 = v22;
  v38 = &mut Stackfffffffffffffff0 as *mut *mut *mut *mut *mut *mut *mut u64;
  match v2 {
    1 => {
      v18 = &mut a2[2];
      /* kuna: unstructured goto to label_100c677e8 */ panic!("kuna: unstructured goto to label_100c677e8");
    }
    2 => {
      v18 = 0x107809e6b as *mut *mut *mut *mut *mut *mut *mut u64;
      a3 = 0x109551858 as *mut *mut *mut *mut *mut *mut *mut u64;
      v22 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c67708 */ panic!("kuna: unstructured goto to label_100c67708");
    }
    3 | 40 => {
      /* kuna: unstructured goto to label_100c67740 */ panic!("kuna: unstructured goto to label_100c67740");
    }
    4 => {
      v18 = 0x107809f18 as *mut *mut *mut *mut *mut *mut *mut u64;
      a3 = 0x109551888 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c676a4 */ panic!("kuna: unstructured goto to label_100c676a4");
    }
    5 | 0xf3 => {
      v29 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c67808 */ panic!("kuna: unstructured goto to label_100c67808");
    }
    6 => {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&mut v7,0x107809f85,0x33,0x1095518a0);
      v18 = 0x107809000 as *mut *mut *mut *mut *mut *mut *mut u64;
      v18 = &mut v18[0x1f7]; // return-dupe
      v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
      v21 = 0x2d;
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&mut v7,_issue_codeCheck_for_Updates_,10,&mut Stackfffffffffffffe28);
      return;
    }
    7 => {
      v22 = a1;
      /* kuna: unstructured goto to label_100c677d0 */ panic!("kuna: unstructured goto to label_100c677d0");
    }
    8 | 0x2c | 0x32 | 0x6a => {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&mut v7,0x107809fe5,0x31,0x1095518b8);
      v18 = 0x10780a016 as *mut *mut *mut *mut *mut *mut *mut u64;
      v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
      v21 = 0x27; // return-dupe
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&mut v7,_issue_codeCheck_for_Updates_,10,&mut Stackfffffffffffffe28);
      return;
      /* kuna: C switch fall-through has no match form; the next arm's body is not duplicated */
    }
    0x25 | 0x2f | 0x31 | 0x43 | 0x65 | 0x69 | 0x79 | 0x7b | 0x81 | 0x83 | 0x89 => {
// label_100c67668:
      a1 = &mut a2[2];
      /* kuna: unstructured goto to label_100c6766c */ panic!("kuna: unstructured goto to label_100c6766c");
    }
    9 => {
      v18 = 0x10780a000 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c676c8 */ panic!("kuna: unstructured goto to label_100c676c8");
    }
    10 | 0xc | 0xe | 0x10 | 0x50 | 0x52 => {
      /* kuna: unstructured goto to label_100c67898 */ panic!("kuna: unstructured goto to label_100c67898");
    }
    0xb | 0xd | 0xf | 0x11 | 0x51 | 0x53 => {
// label_100c6767c:
      /* kuna: unstructured goto to label_100c67680 */ panic!("kuna: unstructured goto to label_100c67680");
    }
    0x14 => {
// label_100c676b0:
      v18 = 0x107809f60 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c676b8 */ panic!("kuna: unstructured goto to label_100c676b8");
    }
    0x15 | 0x17 | 0x1d | 0x1f | 0x37 | 0x39 | 0x55 | 0x5f | 0x77 | 0x7d | 0x7f | 0xdc => {
// label_100c67660:
      a4 = 0x107809000 as *mut i64;
      /* kuna: unstructured goto to label_100c67664 */ panic!("kuna: unstructured goto to label_100c67664");
    }
    0x16 => {
      /* kuna: unstructured goto to label_100c676e4 */ panic!("kuna: unstructured goto to label_100c676e4");
    }
    0x18 => {
      loop {
        v11 = v5;
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25preferred_worktree_branch(&mut v38[-0x1e],a2,a3,(v11 as i64 + 0x10) as *mut u8,v30);
        if v38[-0x1e] != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64 { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone((v11 as i64 + 0x10) as *mut u8,&mut v38[-0x1e]);
          v24 = v38[-0x1b];
          v26 = *v24;
          *v24 = (v26 as i64 + 1) as *mut *mut *mut *mut *mut u64;
          if (0xffffffffffffffff as *mut *mut *mut *mut *mut u64) <= v26 {
            (*(SoftwareBreakpoint(1,0x100c67d04) as *mut *const ()))(); // jump-as-call, return-dupe
            return;
          }
          *((v11 as i64 + 0x28) as *mut *mut *mut *mut *mut *mut *mut u64) = v24;
          v24 = *((v11 as i64 + 0x20) as *mut *mut *mut *mut *mut *mut *mut u64);
          v27 = *((v11 as i64 + 0x28) as *mut *mut *mut *mut *mut *mut *mut u64);
          *(&mut v38[-0x1a] as *mut [u8; 16]) = *((v11 as i64 + 0x10) as *mut [u8; 16]);
          v38[-0x18] = v24;
          v38[-0x17] = v27;
        }
        else {
          v38[-0x1a] = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64;
        }
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow18default_head_fetch((v11 as i64 + 0x10) as *mut u8,v32,&mut v38[-0x20],&mut v38[-0x1a],0,v31);
        v24 = v32[0x120];
        v16 = *v24[2];
        *v24[2] = (v16 as i64 + 1) as *mut *mut *mut *mut u64;
        if (v16 as i64) < 0 {
          (*(SoftwareBreakpoint(1,0x100c67d04) as *mut *const ()))();
          return;
        }
        v27 = v24[2] as *mut *mut *mut *mut *mut *mut u64;
        v38[-0x1a] = 0x2 as *mut *mut *mut *mut *mut *mut u64;
        v38[-0x11] = v27;
        *(&mut v38[-0x10] as *mut [u8; 16]) = *(&mut v38[-0x20] as *mut [u8; 16]);
        v46 = __RINvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB8_6Thread34add_worktree_with_preferred_branchNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB1x_11DeltaWindow18default_head_fetchs0_0INtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB2H_6future6future6Futurep6OutputINtNtB2H_6result6ResultINtNtB2H_6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git12FetchOutcomeENtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EENCNvMs_NtB1x_15thread_creationB1V_21register_agent_threads_0NCNCB6p_s_00EB1x_(v29,&mut v24[3],&mut v38[-0x20],&mut v38[-0x1a],&mut v38[-0x1e],(v11 as i64 + 0x10) as *mut u8,&mut v38[-0x11]);
        v19 = SUB168(v46,8);
        if *v19 as *mut *const () != core::ptr::null_mut__ {
          (*(*v19 as *mut *const ()))(SUB168(v46,0));
        }
        if v19[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v46,0),v19[1],v19[2]);
        }
        v38[-0x1a] = v36;
        v33 = *((v11 as i64 + 0x16b8) as *mut *mut [u8; 16]);
        v28 = *((v11 as i64 + 0x16b0) as *mut *mut [u8; 16]);
        v12 = v11;
        if v28 == v33 {
          break;
        }
// label_100c67a0c:
        loop {
          *((v12 as i64 + 0x10) as *mut [u8; 16]) = *v28;
          v4 = v12;
          v34 = &mut v28[1];
          if __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCNvMs_NtCs8hsSsqM5tuH_9delta_app15thread_creationNtBX_11DeltaWindow21register_agent_thread0INtB7_5FnMutTRNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdEE8call_mutBX_(&mut v38[-0x1a],(v12 as i64 + 0x10) as *mut u8) & 1 != 0 {
            break;
          }
// label_100c67a28:
          v28 = v34;
          v11 = v4;
          v12 = v11;
          if v28 == v33 {
            /* kuna: unstructured goto to label_100c67b4c */ panic!("kuna: unstructured goto to label_100c67b4c");
          }
        }
        *((v12 as i64 + 0x16b0) as *mut *mut [u8; 16]) = &mut v28[1];
        v3._0_16_ = *v28;
        v13 = v12;
// label_100c67a40:
        *(&mut v38[-0x20] as *mut [u8; 16]) = v3._0_16_;
        *((v13 as i64 + 0x10) as *mut [u8; 16]) = v3._0_16_;
        a2 = (*(&mut v32[0x12a] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
        v14 = v13;
// label_100c67a4c:
        a3 = (*((v32 as i64 + 0x954) as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
        v5 = v14;
      }
      /* kuna: unstructured goto to label_100c67b4c */ panic!("kuna: unstructured goto to label_100c67b4c");
    }
    0x1b | 0x23 | 0x27 | 0x49 | 0x59 | 0x5b | 99 | 0x67 | 0x6d | 0x73 | 0x85 | 0x87 => {
// label_100c6765c:
      v25 = (v25 as i64 + 0xe42) as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c67660 */ panic!("kuna: unstructured goto to label_100c67660");
    }
    0x1c => {
      v18 = (v18 as i64 + 0xe89) as *mut *mut *mut *mut *mut *mut *mut u64; // return-dupe
      v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
      v21 = 0x1e;
    }
    0x1e | 0x24 => {
// label_100c67680:
      /* kuna: unstructured goto to label_100c67688 */ panic!("kuna: unstructured goto to label_100c67688");
    }
    32 => {
      /* kuna: unstructured goto to label_100c67980 */ panic!("kuna: unstructured goto to label_100c67980");
    }
    0x22 => {
      /* kuna: unstructured goto to label_100c679c8 */ panic!("kuna: unstructured goto to label_100c679c8");
    }
    0x26 | 0x91 | 0x94 | 0x9c | 0xa3 | 0xa6 | 0xaa | 0xb2 | 0xb4 | 200 | 0xcc | 0xd3 | 0xda | 0xde | 0xe0 | 0xe5 | 0xeb | 0xef | 0xf4 | 0xfc | 0xff => {
      /* kuna: unstructured goto to label_100c676d8 */ panic!("kuna: unstructured goto to label_100c676d8");
    }
    0x29 | 0x2b | 0x33 | 0x35 | 0x3f | 0x41 | 0x47 => {
// label_100c6766c:
      a2 = v25;
      /* kuna: unstructured goto to label_100c67674 */ panic!("kuna: unstructured goto to label_100c67674");
    }
    0x2a => {
      return;
    }
    0x2e | 0x88 => {
      v21 = 0x27;
    }
    0x30 | 0x40 => {
      return;
    }
    0x34 => {
      /* kuna: unstructured goto to label_100c67a28 */ panic!("kuna: unstructured goto to label_100c67a28");
    }
    0x36 => {
      /* kuna: unstructured goto to label_100c67a00 */ panic!("kuna: unstructured goto to label_100c67a00");
    }
    0x38 => {
// label_100c67768:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v7,v6,0x109551870);
      v18 = 0x107809efb as *mut *mut *mut *mut *mut *mut *mut u64;
// label_100c67784:
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(&mut Stackfffffffffffffe28,v18,0x1d);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&mut v7,_issue_codeCheck_for_Updates_,10,&mut Stackfffffffffffffe28);
      *(&mut a1[0x25] as *mut u8) = 0;
      return;
    }
    0x3a => {
// label_100c6775c:
      a2 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut u64;
      v22 = v6;
      /* kuna: unstructured goto to label_100c67764 */ panic!("kuna: unstructured goto to label_100c67764");
    }
    0x3c => {
      return;
    }
    0x3e => {
      /* kuna: unstructured goto to label_100c67934 */ panic!("kuna: unstructured goto to label_100c67934");
    }
    0x42 => {
      /* kuna: unstructured goto to label_100c67a40 */ panic!("kuna: unstructured goto to label_100c67a40");
    }
    0x44 | 0x54 => {
      /* kuna: unstructured goto to label_100c679d8 */ panic!("kuna: unstructured goto to label_100c679d8");
    }
    0x45 | 0x61 | 0x6f | 0x78 => {
// label_100c67664:
      a4 = (a4 as i64 + 0xe59) as *mut i64;
      /* kuna: unstructured goto to label_100c67668 */ panic!("kuna: unstructured goto to label_100c67668");
    }
    0x46 => {
// label_100c67708:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v22,v18,0x1e,a3);
      v18 = 0x107809000 as *mut *mut *mut *mut *mut *mut *mut u64;
      v18 = (v18 as i64 + 0xe89) as *mut *mut *mut *mut *mut *mut *mut u64;
      v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
      v21 = 0x1e;
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&mut v7,_issue_codeCheck_for_Updates_,10,&mut Stackfffffffffffffe28);
      return;
      /* kuna: C switch fall-through has no match form; the next arm's body is not duplicated */
    }
    0x1a => {
// label_100c67980:
      v38 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut u64;
      v47 = 0;
      v9 = v8 as *mut u64;
      v8[0] = 0;
      v7 = &mut Stackfffffffffffffff0 as *mut *mut *mut *mut *mut *mut *mut u64;
// label_100c679a4:
      *((v9 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v22;
      v30 = &mut a3[0x284];
      v15 = a3[0x297] == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64;
      v24 = v9;
      v18 = a2;
      v29 = a3;
      v31 = a4;
      v32 = a1;
// label_100c679c8:
      if !v15 {
        a2 = v29[0x298] as *mut *mut *mut *mut *mut *mut *mut u64;
        a3 = v29[0x299] as *mut *mut *mut *mut *mut *mut *mut u64;
        a1 = &mut v29[2];
        v27 = v24;
// label_100c679d8:
        v24 = v27;
        __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateuNCINvMsF_BR_NtBR_6Thread8set_nameReE0ECs8hsSsqM5tuH_9delta_app(a1,a2,a3);
      }
      v28 = v18[1] as *mut [u8; 16];
      v35 = v18[2];
      v33 = &mut v28[v35 as i64];
      *((v24 as i64 + 0x16b0) as *mut *mut [u8; 16]) = v28;
      v10 = v24;
      /* kuna: unstructured goto to label_100c679e8 */ panic!("kuna: unstructured goto to label_100c679e8");
    }
    0x48 => {
// label_100c676a4:
      v22 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut u64;
      a2 = 0x48 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c676ac */ panic!("kuna: unstructured goto to label_100c676ac");
    }
    0x4a | 0x84 => {
      /* kuna: unstructured goto to label_100c67830 */ panic!("kuna: unstructured goto to label_100c67830");
    }
    0x4c => {
// label_100c67688:
// label_100c6768c:
      __RNvNtCs5yj3heXl1W2_12delta_common13error_reports25connectivity_error_report(a1,a2,a3,a4,a5); // tail-call
      return;
    }
    0x58 => {
      /* kuna: unstructured goto to label_100c67860 */ panic!("kuna: unstructured goto to label_100c67860");
    }
    0x5a => {
      /* kuna: unstructured goto to label_100c679a4 */ panic!("kuna: unstructured goto to label_100c679a4");
    }
    0x5c => {
      return;
    }
    0x5e => {
      /* kuna: unstructured goto to label_100c67a0c */ panic!("kuna: unstructured goto to label_100c67a0c");
    }
    0x60 => {
      return;
    }
    0x62 => {
      /* kuna: unstructured goto to label_100c679e8 */ panic!("kuna: unstructured goto to label_100c679e8");
    }
    100 => {
      /* kuna: unstructured goto to label_100c67784 */ panic!("kuna: unstructured goto to label_100c67784");
    }
    0x66 => {
// label_100c6774c:
      v18 = 0x107809ec0 as *mut *mut *mut *mut *mut *mut *mut u64;
      v7 = v22;
      /* kuna: unstructured goto to label_100c6775c */ panic!("kuna: unstructured goto to label_100c6775c");
    }
    0x68 => {
// label_100c676ac:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v22,v18,a2,a3);
      /* kuna: unstructured goto to label_100c676b0 */ panic!("kuna: unstructured goto to label_100c676b0");
    }
    0x6c => {
// label_100c67674:
      a3 = 0x17 as *mut *mut *mut *mut *mut *mut *mut u64;
      a5 = 0x12;
      /* kuna: unstructured goto to label_100c6767c */ panic!("kuna: unstructured goto to label_100c6767c");
    }
    0x6e | 0x90 | 0xa2 | 0xb0 | 0xb9 | 199 | 0xcd | 0xd9 | 0xea | 0xfa => {
// label_100c677e8:
      v22 = a1;
      /* kuna: unstructured goto to label_100c677ec */ panic!("kuna: unstructured goto to label_100c677ec");
    }
    0x70 | 0xc9 | 0xec => {
      /* kuna: unstructured goto to label_100c67810 */ panic!("kuna: unstructured goto to label_100c67810");
    }
    0x72 => {
      /* kuna: unstructured goto to label_100c678b4 */ panic!("kuna: unstructured goto to label_100c678b4");
    }
    0x74 | 0x80 => {
// label_100c677d0:
      /* kuna: unstructured goto to label_100c677d4 */ panic!("kuna: unstructured goto to label_100c677d4");
    }
    0x76 => {
      /* kuna: unstructured goto to label_100c67854 */ panic!("kuna: unstructured goto to label_100c67854");
    }
    0x7a => {
      /* kuna: unstructured goto to label_100c6781c */ panic!("kuna: unstructured goto to label_100c6781c");
    }
    0x7c => {
      /* kuna: unstructured goto to label_100c67968 */ panic!("kuna: unstructured goto to label_100c67968");
    }
    0x7e => {
      /* kuna: unstructured goto to label_100c67a4c */ panic!("kuna: unstructured goto to label_100c67a4c");
    }
    0x82 => {
      v18 = &mut v18[0x1f7];
      v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
      v21 = 0x2d;
    }
    0x86 | 0x9e | 0xd5 | 0xf6 => {
// label_100c677f8:
// label_100c677fc:
      __RNvNtCs5yj3heXl1W2_12delta_common13error_reports33shared_thread_lookup_error_report(v22,v18); // tail-call
      return;
    }
    0x8a => {
      v21 = 0x25; // return-dupe
    }
    0x8b | 0xa7 => {
      /* kuna: unstructured goto to label_100c677f8 */ panic!("kuna: unstructured goto to label_100c677f8"); // return-dupe
    }
    0x8c | 0x99 | 0xa1 | 0xaf | 0xbd | 0xbf | 0xd8 | 0xf1 | 0xf9 | 0xfd => {
      /* kuna: unstructured goto to label_100c677dc */ panic!("kuna: unstructured goto to label_100c677dc");
    }
    0x8d => {
      /* kuna: unstructured goto to label_100c677fc */ panic!("kuna: unstructured goto to label_100c677fc");
    }
    0x8e | 0xad | 0xbb | 0xc6 | 0xcf | 0xe9 => {
// label_100c67808:
      v22 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c6780c */ panic!("kuna: unstructured goto to label_100c6780c");
    }
    0x8f | 0x97 | 0x9b | 0xa0 | 0xac | 0xba | 0xce | 0xd0 | 0xd2 | 0xd7 | 0xf8 => {
// label_100c677ec:
      __RNvNtCs5yj3heXl1W2_12delta_common13error_reports33shared_thread_lookup_error_report(v22,v18);
      return;
    }
    0x92 | 0x9d | 0xbc | 0xcb | 0xd1 | 0xd4 | 0xee | 0xf5 => {
      /* kuna: unstructured goto to label_100c67828 */ panic!("kuna: unstructured goto to label_100c67828");
    }
    0x93 | 0xa8 | 0xae | 0xc4 | 0xca | 0xe7 | 0xed => {
      /* kuna: unstructured goto to label_100c67814 */ panic!("kuna: unstructured goto to label_100c67814");
    }
    0x95 | 0x98 | 0xc0 | 0xc1 => {
      /* kuna: unstructured goto to label_100c67818 */ panic!("kuna: unstructured goto to label_100c67818");
    }
    0x96 | 0x9a | 0x9f | 0xa9 | 0xab | 0xd6 | 0xf2 | 0xf7 => {
      /* kuna: unstructured goto to label_100c67820 */ panic!("kuna: unstructured goto to label_100c67820");
    }
    0xa4 | 0xdb => {
      return;
    }
    0xa5 => {
      /* kuna: unstructured goto to label_100c6768c */ panic!("kuna: unstructured goto to label_100c6768c");
    }
    0xb1 | 0xdd => {
// label_100c67740:
      v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c6774c */ panic!("kuna: unstructured goto to label_100c6774c");
    }
    0xb3 | 0xdf => {
      return;
    }
    0xb6 | 0xe2 => {
      /* kuna: unstructured goto to label_100c67858 */ panic!("kuna: unstructured goto to label_100c67858");
    }
    0xb7 | 0xe3 => {
      /* kuna: unstructured goto to label_100c677d8 */ panic!("kuna: unstructured goto to label_100c677d8");
    }
    0xbe => {
      /* kuna: unstructured goto to label_100c677d4 */ panic!("kuna: unstructured goto to label_100c677d4");
    }
    0xc2 => {
// label_100c676b8:
      v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
      v21 = 0x25;
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&mut v7,_issue_codeCheck_for_Updates_,10,&mut Stackfffffffffffffe28);
      return;
      /* kuna: C switch fall-through has no match form; the next arm's body is not duplicated */
    }
    0x4e => {
// label_100c676c8:
      v18 = (v18 as i64 + 0x3d) as *mut *mut *mut *mut *mut *mut *mut u64;
      a3 = 0x1095518d0 as *mut *mut *mut *mut *mut *mut *mut u64;
      v22 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c676d8 */ panic!("kuna: unstructured goto to label_100c676d8");
    }
    0xc3 | 0xe6 => {
// label_100c67764:
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v22,v18,a2);
      /* kuna: unstructured goto to label_100c67768 */ panic!("kuna: unstructured goto to label_100c67768");
    }
    0xc5 | 0xe8 => {
      /* kuna: unstructured goto to label_100c6782c */ panic!("kuna: unstructured goto to label_100c6782c");
    }
    0xf0 => {
      /* kuna: unstructured goto to label_100c6780c */ panic!("kuna: unstructured goto to label_100c6780c");
    }
    0xfb | 0xfe => {
      /* kuna: unstructured goto to label_100c67824 */ panic!("kuna: unstructured goto to label_100c67824");
    }
    _ => {
      v25 = 0x107809000 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_100c6765c */ panic!("kuna: unstructured goto to label_100c6765c");
    }
    
  }
// label_100c67930:
  __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
// label_100c67934:
  __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&mut v7,_issue_codeCheck_for_Updates_,10,&mut Stackfffffffffffffe28);
  return;
// label_100c679e8:
  *((v10 as i64 + 0x16b8) as *mut *mut [u8; 16]) = v33;
  v36 = (v10 as i64 + 0x16c0) as *mut *mut *mut *mut *mut *mut u64;
  *((v10 as i64 + 0x16c0) as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v30;
  *((v10 as i64 + 0x16c8) as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v29;
  v11 = v10;
  /* kuna: unstructured goto to label_100c67a00 */ panic!("kuna: unstructured goto to label_100c67a00");
// label_100c676d8:
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v22,v18,0x2f,a3);
  v18 = 0x10780a000 as *mut *mut *mut *mut *mut *mut *mut u64;
  v18 = (v18 as i64 + 0x6c) as *mut *mut *mut *mut *mut *mut *mut u64; // return-dupe
  v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
  v21 = 0x20;
  __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
  __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&mut v7,_issue_codeCheck_for_Updates_,10,&mut Stackfffffffffffffe28);
  return;
// label_100c676e4:
  v18 = (v18 as i64 + 0x6c) as *mut *mut *mut *mut *mut *mut *mut u64;
  v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
  v21 = 0x20;
  /* kuna: unstructured goto to label_100c67930 */ panic!("kuna: unstructured goto to label_100c67930");
// label_100c677d4:
  /* kuna: unstructured goto to label_100c677d8 */ panic!("kuna: unstructured goto to label_100c677d8");
// label_100c6780c:
  v18 = a2;
  /* kuna: unstructured goto to label_100c67810 */ panic!("kuna: unstructured goto to label_100c67810");
// label_100c67810:
  __RNvNtCs5yj3heXl1W2_12delta_common13error_reports24thread_load_error_report(v22,v18);
  /* kuna: unstructured goto to label_100c67814 */ panic!("kuna: unstructured goto to label_100c67814");
// label_100c67820:
  v18 = (v18 as i64 + 0xb5a) as *mut *mut *mut *mut *mut *mut *mut u64;
  /* kuna: unstructured goto to label_100c67824 */ panic!("kuna: unstructured goto to label_100c67824");
// label_100c67824:
  v22 = &mut Stackfffffffffffffe28 as *mut *mut *mut *mut *mut *mut *mut u64;
  /* kuna: unstructured goto to label_100c67828 */ panic!("kuna: unstructured goto to label_100c67828");
// label_100c67828:
  a2 = 0x11 as *mut *mut *mut *mut *mut *mut *mut u64;
  /* kuna: unstructured goto to label_100c6782c */ panic!("kuna: unstructured goto to label_100c6782c");
// label_100c6782c:
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v22,v18,a2);
  /* kuna: unstructured goto to label_100c67830 */ panic!("kuna: unstructured goto to label_100c67830");
// label_100c67830:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
  if v28 == core::ptr::null_mut__ {
// label_100c67968:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *(*v28 as *mut *mut *mut *mut *mut *mut u64) = 0x1 as *mut *mut *mut *mut *mut u64;
  *((*v28 as i64 + 8) as *mut *mut *mut *mut *mut *mut u64) = 0x1 as *mut *mut *mut *mut *mut u64;
  /* kuna: unstructured goto to label_100c67854 */ panic!("kuna: unstructured goto to label_100c67854");
// label_100c67854:
  v3._8_8_ = v49;
  v3._0_8_ = v48 as u64;
  /* kuna: unstructured goto to label_100c67858 */ panic!("kuna: unstructured goto to label_100c67858");
// label_100c67858:
  v23 = v50;
  v54._0_16_ = v3._0_16_;
  /* kuna: unstructured goto to label_100c67860 */ panic!("kuna: unstructured goto to label_100c67860");
// label_100c67860:
  if v53 == v51 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v29[0x16]);
  }
  v22 = (v52 + v53 * 0x28) as *mut *mut *mut *mut *mut *mut *mut u64;
  *v22 = v54._0_8_ as *mut *mut *mut *mut *mut *mut u64;
  v22[1] = v54._8_8_ as *mut *mut *mut *mut *mut *mut u64;
  v22[2] = v23 as *mut *mut *mut *mut *mut *mut u64;
  v22[3] = v28 as *mut *mut *mut *mut *mut *mut u64;
  /* kuna: unstructured goto to label_100c67898 */ panic!("kuna: unstructured goto to label_100c67898");
// label_100c67898:
  v22[4] = 0x109506098 as *mut *mut *mut *mut *mut *mut u64;
  /* kuna: unstructured goto to label_100c678ac */ panic!("kuna: unstructured goto to label_100c678ac");
// label_100c677d8:
// label_100c677dc:
  __RNvNtCs5yj3heXl1W2_12delta_common13error_reports35unregistered_repository_join_report(v22); // tail-call
  return;
// label_100c67a00:
  v38[-0x1a] = v36;
  v30 = *v31 as *mut *mut *mut *mut *mut *mut *mut u64;
  v12 = v11;
  if v35 != core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_100c67a0c */ panic!("kuna: unstructured goto to label_100c67a0c");
  }
// label_100c67b4c:
  v38[-0x1e] = v29 as *mut *mut *mut *mut *mut *mut u64;
  v38[-0x1a] = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64;
  *((v11 as i64 + 0x10) as *mut *mut *mut *mut *mut *mut *mut *mut u64) = &mut v38[-0x1e];
  *((v11 as i64 + 0x18) as *mut *mut *mut *mut *mut *mut *mut *mut u64) = &mut v32[0x126];
  *((v11 as i64 + 0x20) as *mut *mut *mut *mut *mut *mut *mut *mut u64) = &mut v38[-0x1a];
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v30,&mut v32[0x126],_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,(v11 as i64 + 0x10) as *mut u8,0x10954b140);
  v24 = v38[-0x1a];
  if v24 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64 {
    v27 = v38[-0x19];
    v45 = v31[1];
    v37 = v31[2];
    if (v37 != -1 && (v17 = *((v37 + 8) as *mut i64), *((v37 + 8) as *mut i64) = v17 + 1, v17 < 0)) {
      (*(SoftwareBreakpoint(1,0x100c67d04) as *mut *const ()))();
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn((v11 as i64 + 0x1648) as *mut u8,v30,0x1095518e8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x150,8) as *mut u64;
    if v19 != core::ptr::null_mut__ { // branch-flip
      v19[2] = v45;
      v46 = *(&mut v31[3] as *mut [u8; 16]);
      v21 = *((v11 as i64 + 0x1688) as *mut u64);
      v40 = *((v11 as i64 + 0x1690) as *mut u64);
      v41 = *((v11 as i64 + 0x1698) as *mut u64);
      v43 = *((v11 as i64 + 0x16a0) as *mut u64);
      v44 = *((v11 as i64 + 0x1668) as *mut [u8; 16]);
      *(&mut v19[0xc] as *mut [u8; 16]) = *((v11 as i64 + 0x1678) as *mut [u8; 16]);
      v19[0xe] = v21;
      v19[0xf] = v40;
      v19[0x10] = v41;
      v19[0x11] = v43;
      v39 = *((v11 as i64 + 0x1648) as *mut [u8; 16]);
      v42 = *((v11 as i64 + 0x1658) as *mut [u8; 16]);
      *(&mut v19[4] as *mut [u8; 16]) = v46;
      *(&mut v19[6] as *mut [u8; 16]) = v39;
      *v19 = v24 as u64;
      v19[1] = v27 as u64;
      v19[3] = v37;
      v19[0x12] = *((v11 as i64 + 0x16a8) as *mut u64);
      *(&mut v19[8] as *mut [u8; 16]) = v42;
      *(&mut v19[10] as *mut [u8; 16]) = v44;
      *(&mut v19[0x29] as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v20 != core::ptr::null_mut__ {
        *v20 = v19 as u64;
        v20[1] = 0x109547060;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtNtCsjRfj4QlNGuc_5tools13create_thread22CreateThreadStartErrorEEL_EEECs8hsSsqM5tuH_9delta_app(&mut v38[-0x1a],&mut v30[0x53],v20,0x109547080,0x1095518e8);
        if *(&mut v29[0x2b7] as *mut u8) == 0xff {
          *((v11 as i64 + 0x10) as *mut *mut *mut *mut *mut *mut *mut u64) = v35;
          __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events15thread_activity18ThreadCreatedEventNCNvMs_NtCs8hsSsqM5tuH_9delta_app15thread_creationNtB1J_11DeltaWindow18begin_agent_threads_0EB1J_(v29,(v11 as i64 + 0x10) as *mut u8);
        }
        memcpy((v11 as i64 + 0x10) as *mut u8,v29,0x1638);
        __RINvNtCs9gzNNEMJy83_12delta_runner13agent_threads18start_agent_threadNtNtCs8hsSsqM5tuH_9delta_app15thread_creation21WindowAgentThreadHostEB19_(*((v11 as i64 + 8) as *mut u64),v18,(v11 as i64 + 0x10) as *mut u8,&mut v38[-0x1a],v30);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x150);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109547e10);
  (*(SoftwareBreakpoint(1,0x100c67d04) as *mut *const ()))();
  return;
// label_100c67814:
  v15 = v1 == 2;
// label_100c67818:
  if v15 {
// label_100c6781c:
    v18 = 0x107809000 as *mut *mut *mut *mut *mut *mut *mut u64;
    /* kuna: unstructured goto to label_100c67820 */ panic!("kuna: unstructured goto to label_100c67820");
  }
// label_100c678ac:
  a2 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut u64;
// label_100c678b4:
  memcpy(a1,a2,0x130);
  return;
}
