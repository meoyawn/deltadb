// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1010ae44c
// Symbol: __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView3new
// Demangled: <delta_app::subagent_view::SubagentView>::new

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView3new(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut i32, mut a3: *mut u8, mut a4: *mut u64, mut a5: *mut u64, mut a6: *mut u64, mut a7: *mut i64, mut a8: u8, mut a9: u64, mut a10: *mut i64) // return-dupe x2
{
  let mut v1: u32; // stack - 0x2bdc | w1 | w26
  let mut v2: u32; // stack - 0x2bcc | w2
  let mut v3: u8; // tmp
  let mut v4: [u8; 8]; // q0 | stack - 0x2af4 | stack - 0x2af5 | stack - 0x2af6 | stack - 0x2af7 | stack - 0x2af8 | stack - 0x2afc | stack - 0x2b00 | stack - 0x2b30 | stack - 0xe8 | x28
  let mut v5: [u8; 16]; // q1 | stack - 0x15fc | stack - 0x1600 | x1:x0
  let mut v6: [u8; 16]; // q0 | stack - 0x15fc | stack - 0x1600
  let mut v7: [u8; 16]; // q2 | x1:x0
  let mut v8: [u8; 16]; // q1
  let mut v9: [u8; 16]; // q1 | stack - 0xe0 | stack - 0xe1 | stack - 0xe5 | stack - 0xe7 | stack - 0xe8
  let mut v10: [u8; 16]; // q0 | stack - 0x98 | stack - 0xa0
  let mut v11: *mut i64; // stack + 0x8 | stack - 0x2bb8 | x20 | x26 | x8
  let mut v12: *mut i32; // stack - 0x2ae8 | x21
  let mut v13: i32; // stack - 0x2af4 | stack - 0xe5 | w8 | w9
  let mut v14: [u8; 32]; // stack - 0x108
  let mut v15: u32; // stack - 0xbd | stack - 0xc0 | w9
  let mut v16: *mut u64; // stack - 0x2b28 | stack - 0x2bd8 | x23 | x5
  let mut v17: [i32; 2]; // stack - 0x2afc | stack - 0x2b00
  let mut v18: u64; // d0 | d1 | stack - 0x2ae0 | stack - 0xa0
  let mut v19: u8; // stack - 0xe8 | w8
  let mut v20: [i32; 2]; // stack - 0x15fc | stack - 0x1600 | stack - 0x2afc | stack - 0x2b00 | w8
  let mut v21: u32; // stack - 0x2bb0 | w1
  let mut v22: [u8; 16]; // q0 | stack - 0x2b90
  let mut v23: u64; // d1 | stack - 0x2b70
  let mut v24: u64; // stack - 0xe0
  let mut v25: [u8; 16]; // q0 | q1 | q2 | stack - 0x2b20 | stack - 0x2b90 | x0 | x9
  let mut v26: u64; // d1 | stack - 0x2b50
  let mut v27: [u8; 4]; // stack - 0x2af8 | w9
  let mut v28: i64; // d0 | d1 | tmp_ldxn | x1 | x10 | x16 | x20 | x24 | x8
  let mut v29: u8; // w0
  let mut v30: u32; // w0 | w25
  let mut v31: *mut [u8; 16]; // x0
  let mut v32: *mut [u8; 16]; // stack - 0x15e0 | stack - 0x2c00 | x0 | x25 | x8
  let mut v33: *mut u64; // x0 | x24
  let mut v34: *mut i64; // x8
  let mut v35: *mut i64; // x8
  let mut v36: u64; // x12 | x9
  let mut v37: u64; // x9
  let mut v38: i64; // x10
  let mut v39: *mut i64; // d0 | stack - 0x2af0 | x0 | x11 | x20 | x24
  let mut v40: *mut i64; // x11
  let mut v41: u64; // x12
  let mut v42: u64; // x13
  let mut v43: u64; // d1 | x14
  let mut v44: u64; // d1 | x12 | x14
  let mut v45: u64; // x14
  let mut v46: u64; // d0 | x15
  let mut v47: u64; // d0 | stack - 0x2ad8 | x13 | x15
  let mut v48: *mut u8; // stack - 0x2bc0 | x0 | x2 | x21 | x9
  let mut v49: *mut u64; // stack - 0x2b28 | stack - 0x2bd8 | x1 | x23 | x5
  let mut v50: *mut [u8; 16]; // stack - 0x15e0 | stack - 0x2c00 | x0 | x25 | x8
  let mut v51: *mut i32; // stack - 0x2b30 | stack - 0x2c08 | x1 | x27
  let mut v52: i64; // stack - 0x2b00 | stack - 0x2b30 | stack - 0xe8 | x28
  let mut v53: [u8; 16]; // d0 | q0 | x1:x0
  let mut v54: i64; // d0 | d1 | x16
  let mut v55: [u8; 16]; // d0 | q0 | x1:x0
  let mut v56: [u8; 16]; // d0 | q0 | q1 | q8 | x1:x0
  let mut v57: [u8; 16]; // d0 | q0 | q2 | x1:x0
  let mut v58: i64; // d0
  let mut v59: [u8; 16]; // q0 | q8
  let mut v60: u64; // d0 | q0 | stack + 0x0 | x21
  let mut v61: u64; // d1 | q0
  let mut v62: u64; // q1 | q2
  let mut v63: *mut u64; // stack - 0x2bf8 | x26 | x3 | x8
  let mut v64: *mut i64; // stack - 0x2bf0 | x22 | x6 | x8
  let mut v65: *mut u64; // stack - 0x2b28 | stack - 0x2bd8 | x23 | x5 | x9
  let mut v66: u32; // stack - 0x2bac | w2
  let mut v67: u64; // q0 | stack - 0x2ba8
  let mut v68: u64; // d1 | stack - 0x2ba0
  let mut v69: u64; // q1 | stack - 0x2b98
  let mut v70: [u8; 16]; // q1 | stack - 0x2b80
  let mut v71: u64; // q1 | stack - 0x2b68
  let mut v72: u64; // d0 | stack - 0x2b60
  let mut v73: u64; // q0 | stack - 0x2b58
  let mut v74: u64; // q1 | stack - 0x2b48
  let mut v75: u64; // d0 | stack - 0x2b40
  let mut v76: u64; // q0 | stack - 0x2b38
  let mut v77: [u8; 16]; // q1 | stack - 0x2b10 | stack - 0x2b80
  let mut v78: i32; // stack - 0x2af4 | stack - 0xbd | stack - 0xe5 | w8 | w9
  let mut v79: *mut i64; // d0 | stack - 0x2af0 | stack - 0x2b20 | x0 | x20 | x24 | x8
  let mut v80: *mut i32; // d0 | q0 | stack - 0x2ae8 | x21
  let mut v81: [u8; 16]; // q0 | q1 | stack - 0x15e0 | stack - 0x2ad8 | stack - 0x2ae0 | stack - 0x2b30 | stack - 0xb8 | stack - 0xbc | stack - 0xc0 | x13 | x8
  let mut v82: [u8; 16]; // q2 | stack - 0x2ad0 | stack - 0x2b20 | stack - 0xb0
  let mut v83: u64; // stack - 0x2070
  let mut v84: *mut u64; // q0 | stack - 0x15f8 | x0 | x13 | x9
  let mut v85: *mut i64; // stack - 0x15f0 | stack - 0x2af0 | x12
  let mut v86: *mut i32; // d0 | stack - 0x15e8 | stack - 0x2ae8 | x8
  let mut v87: *mut [u8; 16]; // d1 | stack - 0x15e0 | x10 | x25
  let mut v88: i64; // q1 | stack - 0x15d8 | stack - 0xb8 | x8
  let mut v89: i64; // stack - 0x15d0 | x10
  let mut v90: u64; // stack - 0x15c8
  let mut v91: u64; // stack - 0x15c0
  let mut v92: u64; // stack - 0x15b8 | x9
  let mut v93: u64; // stack - 0x15b0
  let mut v94: u64; // stack - 0x1070
  let mut v95: u8; // stack - 0x14f
  let mut v96: u16; // stack - 0xe7
  let mut v97: i32; // stack - 0x2af4 | stack - 0xe5 | w8 | w9
  let mut v98: u8; // stack - 0xe1
  let mut v99: i64; // stack - 0xd8 | x0
  let mut v100: u32; // stack - 0xbc
  let mut v101: i64; // q1 | stack - 0x2ad8 | stack - 0xb8 | x0
  let mut v102: [u8; 16]; // q2 | stack - 0x15d0 | stack - 0xb0
  let mut v103: u64; // q0 | q1 | stack - 0x2ad8 | stack - 0x98
  let mut v104: u64; // d1 | stack - 0x90
  let mut v105: u64; // q1 | stack - 0x88
  
  v11 = a10;
  v94 = 0;
  v83 = 0;
  v52 = *a10;
  *((v52 + 0x568) as *mut i64) = *((v52 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common14thread_surface13ThreadSurfaceECs8hsSsqM5tuH_9delta_app(v14,v52 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,v14);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v16,v14);
  v4._0_8_ = v52 as [u8; 8];
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,a2);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,a5);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,a6);
  v28 = *a7;
  *a7 = v28 + 1;
  if v28 < 0 {
    (*(SoftwareBreakpoint(1,0x1010af4e4) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  __RNvMs_NtCs5yj3heXl1W2_12delta_common14thread_surfaceNtB4_13ThreadSurface3new(v20,v17,&mut v18,&mut v19,a7,v4);
  __RNvMs_NtCs5yj3heXl1W2_12delta_common14thread_surfaceNtB4_13ThreadSurface10set_frozen(v20,1,v4);
  memcpy(v17,v20,0x14f8);
  if v25._0_8_ != -1 {
    v28 = *((v25._0_8_ + 8) as *mut i64);
    *((v25._0_8_ + 8) as *mut i64) = v28 + -1;
    LORelease();
    if v28 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25._0_8_,0x50,8);
    }
  }
  if *((v52 + 0x148) as *mut i64) != 0 { // branch-flip
    v86 = *((*((v52 + 0x140) as *mut i64) + *((v52 + 0x148) as *mut i64) * 8 + -8) as *mut *mut i32);
  }
  else {
    v86 = core::ptr::null_mut__;
  }
  v87 = CONCAT44(v100,v15) as *mut [u8; 16];
  v88 = v101;
  v90 = SUB168(v102._0_16_,8);
  v89 = SUB168(v102._0_16_,0);
  v85 = SUB168(dat_107bba880,8);
  v84 = SUB168(dat_107bba880,0);
  v20[0] = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v52,v20);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common14thread_surface13ThreadSurfaceECs8hsSsqM5tuH_9delta_app(&mut v21,v52 + 0x28,v14,v17);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v52);
  v1 = *(a3 as *mut u32);
  v2 = *(&mut a3[4] as *mut u32);
  v5._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v52 + 0x28);
  v48 = SUB168(v5._0_16_,0);
  if v48 != core::ptr::null_mut__ {
    v50 = 0x82fccbc2fbb14205 as *mut [u8; 16];
    (**((SUB168(v5._0_16_,8) + 0x18) as *mut *mut *const ()))(v20);
    if v84 == 0xc9d60661509f9b0 as *mut u64 && CONCAT44(v20[1],v20[0]) == -0x7d03343d044ebdfb {
      __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace17default_model_key(v22,v48);
      *((v52 + 0x568) as *mut i64) = *((v52 + 0x568) as *mut i64) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8IpwkmZUuEM_11thread_view14model_selector13ModelSelectorECs8hsSsqM5tuH_9delta_app(&mut v15,v52 + 0x28);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,&mut v15);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v16,&mut v15);
      __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,a2);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,a6);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,a3);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
      v49 = a6;
      v32 = v50;
      v51 = a2;
      if v31 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1010af398 */ panic!("kuna: unstructured goto to label_1010af398");
      }
      v53._8_8_ = 1;
      v53._0_8_ = 1;
      v5._4_4_ = v20[1];
      v5._0_4_ = v20[0];
      v5._8_8_ = v84 as u64;
      v7._8_8_ = v86 as u64;
      v7._0_8_ = v85 as u64;
      *v31 = v53._0_16_;
      v31[1] = v5._0_16_;
      v31[2] = v7._0_16_;
      __RNvMNtCs8IpwkmZUuEM_11thread_view14model_selectorNtB2_13ModelSelector3new(v20,v17,&mut v19,v31,0x109516d48,v4);
      v95 = 0;
      if v25._0_8_ != -1 {
        v28 = *((v25._0_8_ + 8) as *mut i64);
        *((v25._0_8_ + 8) as *mut i64) = v28 + -1;
        LORelease();
        if v28 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25._0_8_,0x50,8);
        }
      }
      if *((v52 + 0x148) as *mut i64) != 0 { // branch-flip
        v80 = *((*((v52 + 0x140) as *mut i64) + *((v52 + 0x148) as *mut i64) * 8 + -8) as *mut *mut i32);
      }
      else {
        v80 = core::ptr::null_mut__;
      }
      v79 = SUB168(dat_107bba920,8);
      v78 = SUB164(dat_107bba920,4);
      v27._0_4_ = SUB164(dat_107bba920,0);
      v17[0] = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v52,v17);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8IpwkmZUuEM_11thread_view14model_selector13ModelSelectorECs8hsSsqM5tuH_9delta_app(&mut v23,v52 + 0x28,&mut v15,v20);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v52);
      v25._0_16_ = v22._0_16_;
      v77._0_16_ = v70._0_16_;
      v16 = a6;
      v4._0_8_ = a2 as [u8; 8];
      *((v52 + 0x568) as *mut i64) = *((v52 + 0x568) as *mut i64) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector16ThinkingSelectorECs8hsSsqM5tuH_9delta_app(v14,v52 + 0x28);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,v14);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v24,v14);
      v98 = ((v52 as u64) >> 0x38) as u8;
      v97 = ((v52 as u64) >> 0x18) as i32;
      v96 = ((v52 as u64) >> 8) as u16;
      v19 = v52 as u8;
      __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,a2);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,a6);
      __RNvMs0_NtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selectorNtB5_16ThinkingSelector3new(v20,v17,&mut v18,v25,&mut v19);
      if v99 != -1 {
        v28 = *((v99 + 8) as *mut i64);
        *((v99 + 8) as *mut i64) = v28 + -1;
        LORelease();
        if v28 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,0x50,8);
        }
      }
      if *((v52 + 0x148) as *mut i64) != 0 { // branch-flip
        v80 = *((*((v52 + 0x140) as *mut i64) + *((v52 + 0x148) as *mut i64) * 8 + -8) as *mut *mut i32);
      }
      else {
        v80 = core::ptr::null_mut__;
      }
      v81._4_4_ = v100;
      v81._0_4_ = v15;
      v81._8_8_ = v101;
      v82._0_16_ = v102._0_16_;
      v79 = SUB168(dat_107bba950,8);
      v78 = SUB164(dat_107bba950,4);
      v27._0_4_ = SUB164(dat_107bba950,0);
      v17[0] = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v52,v17);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector16ThinkingSelectorECs8hsSsqM5tuH_9delta_app(&mut v26,v52 + 0x28,v14,v20);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v52);
      v49 = *(&mut a2[0x264] as *mut *mut u64);
      v64 = a7;
      v65 = a6;
      if v49[2] != 0 {
        /* kuna: unstructured goto to label_1010af3b0 */ panic!("kuna: unstructured goto to label_1010af3b0");
      }
      v49[2] = 0xffffffffffffffff;
      v89 = SUB168(dat_10956fc90,8);
      v88 = SUB168(dat_10956fc90,0);
      v86 = &mut a2[0x264];
      v84 = &mut v49[3];
      v92 = v49[0xb];
      v87 = &mut a2[0x266] as *mut [u8; 16];
      v85 = &mut a2[0x262] as *mut i64;
      v20[1] = (((*(&mut a2[0x266] as *mut i64) + 0x10) as u64) >> 0x20) as i32;
      v20[0] = (*(&mut a2[0x266] as *mut i64) + 0x10) as i32;
      v91 = SUB168(dat_10956fca0,8);
      v90 = SUB168(dat_10956fca0,0);
      v93 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
      if v32 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1010af3a4 */ panic!("kuna: unstructured goto to label_1010af3a4");
      }
      v48 = &mut v19;
      v4._0_16_ = *(&mut a2[0xa0] as *mut [u8; 16]);
      v25._0_16_ = *(&mut a2[0xa4] as *mut [u8; 16]);
      __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtB13_6client17RegisterObserversINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryCs8hsSsqM5tuH_9delta_app(v17,&mut v49[0x66],v4);
      v36 = v27[0] as u64;
      v63 = a4;
      if v27[0] == 0xff {
        v39 = v79;
        /* kuna: unstructured goto to label_1010aea6c */ panic!("kuna: unstructured goto to label_1010aea6c");
      }
      v28 = CONCAT44(v17[1],v17[0]);
      v96 = SUB42(v27._0_4_,2);
      v19 = SUB41(v27._0_4_,1);
      v97 = v78;
      v39 = *(v81._0_8_ as *mut *mut i64);
      v44 = *((v81._0_8_ + 8) as *mut u64);
      v43 = v44 & v81._8_8_;
      v54 = *((v39 as i64 + v43) as *mut i64);
      v46 = CONCAT17(-(v54 < 0),CONCAT16(-((((v54 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v54 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v54 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v54 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v54 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v54 as u64) >> 8) as u8) < b'\0'),-((v54 as u8) < b'\0'))))))));
      v34 = v81._0_8_ as *mut i64;
      v47 = v81._8_8_;
      if v46 == 0 {
        /* kuna: unstructured goto to label_1010af3c8 */ panic!("kuna: unstructured goto to label_1010af3c8");
      }
      loop {
        v46 = (v46 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v46 & 0x5555555555555555) << 1;
        v46 = (v46 & 0xcccccccccccccccc) >> 2 | (v46 & 0x3333333333333333) << 2;
        v46 = (v46 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v46 & 0xf0f0f0f0f0f0f0f) << 4;
        v46 = (v46 & 0xff00ff00ff00ff00) >> 8 | (v46 & 0xff00ff00ff00ff) << 8;
        v46 = (v46 & 0xffff0000ffff0000) >> 0x10 | (v46 & 0xffff0000ffff) << 0x10;
        v46 = v43 + ((LZCOUNT(v46 >> 0x20 | v46 << 0x20) as u64) >> 3) & v44;
        v43 = *((v39 as i64 + v46) as *mut u8) as u64;
        if b'\0' <= *((v39 as i64 + v46) as *mut u8) {
          v54 = *v39;
          v43 = CONCAT17(-(v54 < 0),CONCAT16(-((((v54 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v54 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v54 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v54 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v54 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v54 as u64) >> 8) as u8) < b'\0'),-((v54 as u8) < b'\0'))))))));
          v43 = (v43 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v43 & 0x5555555555555555) << 1;
          v43 = (v43 & 0xcccccccccccccccc) >> 2 | (v43 & 0x3333333333333333) << 2;
          v43 = (v43 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v43 & 0xf0f0f0f0f0f0f0f) << 4;
          v43 = (v43 & 0xff00ff00ff00ff00) >> 8 | (v43 & 0xff00ff00ff00ff) << 8;
          v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
          v46 = (LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3;
          v43 = *((v39 as i64 + v46) as *mut u8) as u64;
        }
        v3 = (v47 >> 0x38) as u8;
        *((v39 as i64 + v46) as *mut u8) = v3 >> 1;
        *((v39 as i64 + (v46 - 8 & v44) + 8) as *mut u8) = v3 >> 1;
        v39 = &mut v39[v46 * -7];
        v39[-7] = v28;
        *(&mut v39[-6] as *mut u8) = v36 as u8;
        *((v39 as i64 + -0x2f) as *mut u32) = CONCAT13(v97 as u8,CONCAT21(v96,v19));
        *((v39 as i64 + -0x2c) as *mut i32) = *(&mut v48[3] as *mut i32);
        v39[-5] = v79 as i64;
        v39[-4] = v80 as i64;
        v39[-3] = 0;
        v39[-2] = 8;
        v39[-1] = 0;
        v55._0_8_ = v34[2] - (v43 & 1);
        v55._8_8_ = v34[3] + 1;
        *(&mut v34[2] as *mut [u8; 16]) = v55._0_16_;
        v51 = a2;
// label_1010aea6c:
        __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channeluECs8hsSsqM5tuH_9delta_app(v17,1);
        v12 = v80;
        v4._4_4_ = v17[1];
        v4._0_4_ = v17[0];
        v4[8] = v27[0];
        v4[9] = v27[1];
        v4[10] = v27[2];
        v4[0xb] = v27[3];
        v4._12_4_ = v78;
        v25._0_8_ = v79 as u64;
        v28 = v39[-1];
        if v28 == v39[-3] {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb();
        }
        v50 = (v39[-2] + v28 * 0x18) as *mut [u8; 16];
        *v50 = v4._0_16_;
        *(v50[1] as *mut u64) = v25._0_8_;
        v39[-1] = v28 + 1;
        __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewEINtB3_10ContextExtB1k_E21observe_delta_changesNCNCNvMB1m_B1k_3news1_00EB1o_(&mut v18,v11,v12);
        v4._0_16_ = *(&mut v51[0x70] as *mut [u8; 16]);
        v25._0_16_ = *(&mut v51[0x74] as *mut [u8; 16]);
        __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtB13_6client17RegisterObserversINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryCs8hsSsqM5tuH_9delta_app(v17,&mut v49[0x66],v4);
        if v27[0] != 0xff { // branch-flip
          v96 = SUB42(v27._0_4_,2);
          v19 = SUB41(v27._0_4_,1);
          v97 = v78;
          v13 = v97;
          v39 = *(v81._0_8_ as *mut *mut i64);
          v36 = *((v81._0_8_ + 8) as *mut u64);
          v44 = v36 & v81._8_8_;
          v28 = *((v39 as i64 + v44) as *mut i64);
          v47 = CONCAT17(-(v28 < 0),CONCAT16(-((((v28 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v28 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v28 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v28 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v28 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v28 as u64) >> 8) as u8) < b'\0'),-((v28 as u8) < b'\0'))))))));
          if v47 == 0 {
            v28 = 8;
            loop {
              v44 = v44 + v28 & v36;
              v54 = *((v39 as i64 + v44) as *mut i64);
              v47 = CONCAT17(-(v54 < 0),CONCAT16(-((((v54 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v54 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v54 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v54 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v54 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v54 as u64) >> 8) as u8) < b'\0'),-((v54 as u8) < b'\0'))))))));
              v28 += 8;
              if !(v47 == 0) {
                break;
              }
            }
          }
          v47 = (v47 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v47 & 0x5555555555555555) << 1;
          v47 = (v47 & 0xcccccccccccccccc) >> 2 | (v47 & 0x3333333333333333) << 2;
          v47 = (v47 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v47 & 0xf0f0f0f0f0f0f0f) << 4;
          v47 = (v47 & 0xff00ff00ff00ff00) >> 8 | (v47 & 0xff00ff00ff00ff) << 8;
          v47 = (v47 & 0xffff0000ffff0000) >> 0x10 | (v47 & 0xffff0000ffff) << 0x10;
          v47 = v44 + ((LZCOUNT(v47 >> 0x20 | v47 << 0x20) as u64) >> 3) & v36;
          v44 = *((v39 as i64 + v47) as *mut u8) as u64;
          if b'\0' <= *((v39 as i64 + v47) as *mut u8) {
            v28 = *v39;
            v44 = CONCAT17(-(v28 < 0),CONCAT16(-((((v28 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v28 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v28 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v28 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v28 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v28 as u64) >> 8) as u8) < b'\0'),-((v28 as u8) < b'\0'))))))));
            v44 = (v44 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v44 & 0x5555555555555555) << 1;
            v44 = (v44 & 0xcccccccccccccccc) >> 2 | (v44 & 0x3333333333333333) << 2;
            v44 = (v44 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v44 & 0xf0f0f0f0f0f0f0f) << 4;
            v44 = (v44 & 0xff00ff00ff00ff00) >> 8 | (v44 & 0xff00ff00ff00ff) << 8;
            v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
            v47 = (LZCOUNT(v44 >> 0x20 | v44 << 0x20) as u64) >> 3;
            v44 = *((v39 as i64 + v47) as *mut u8) as u64;
          }
          *((v39 as i64 + v47) as *mut u8) = SUB161(v81._0_16_,0xf) >> 1;
          *((v39 as i64 + (v47 - 8 & v36) + 8) as *mut u8) = SUB161(v81._0_16_,0xf) >> 1;
          v39 = &mut v39[v47 * -7];
          v39[-7] = CONCAT44(v17[1],v17[0]);
          *(&mut v39[-6] as *mut u8) = v27[0];
          v97._0_1_ = v78 as u8;
          *((v39 as i64 + -0x2f) as *mut u32) = CONCAT13(v97 as u8,SUB43(v27._0_4_,1));
          *((v39 as i64 + -0x2c) as *mut i32) = v78;
          v39[-5] = v79 as i64;
          v39[-4] = v80 as i64;
          v39[-3] = 0;
          v39[-2] = 8;
          v39[-1] = 0;
          v56._0_8_ = *((v81._0_8_ + 0x10) as *mut i64) - (v44 & 1);
          v56._8_8_ = *((v81._0_8_ + 0x18) as *mut i64) + 1;
          *((v81._0_8_ + 0x10) as *mut [u8; 16]) = v56._0_16_;
          v97 = v13;
        }
        else {
          v39 = v79;
        }
        __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channeluECs8hsSsqM5tuH_9delta_app(v17,1);
        v12 = v80;
        v4._4_4_ = v17[1];
        v4._0_4_ = v17[0];
        v4[8] = v27[0];
        v4[9] = v27[1];
        v4[10] = v27[2];
        v4[0xb] = v27[3];
        v4._12_4_ = v78;
        v25._0_8_ = v79 as u64;
        v28 = v39[-1];
        if v28 == v39[-3] {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb();
        }
        v50 = (v39[-2] + v28 * 0x18) as *mut [u8; 16];
        *v50 = v4._0_16_;
        *(v50[1] as *mut u64) = v25._0_8_;
        v39[-1] = v28 + 1;
        __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewEINtB3_10ContextExtB1k_E21observe_delta_changesNCNCNvMB1m_B1k_3news1_0s_0EB1o_(&mut v19,v11,v12);
        v4._0_16_ = *(&mut v51[0x28] as *mut [u8; 16]);
        v25._0_16_ = *(&mut v51[0x2c] as *mut [u8; 16]);
        __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtB13_6client17RegisterObserversINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryCs8hsSsqM5tuH_9delta_app(v17,&mut v49[0x66],v4);
        if v27[0] != 0xff { // branch-flip
          v100._0_3_ = ((v78 as u32) >> 8) as [u8; 3];
          v15._0_3_ = SUB43(v27._0_4_,1);
          v15._3_1_ = v78 as u8;
          v39 = *(v81._0_8_ as *mut *mut i64);
          v36 = *((v81._0_8_ + 8) as *mut u64);
          v44 = v36 & v81._8_8_;
          v28 = *((v39 as i64 + v44) as *mut i64);
          v47 = CONCAT17(-(v28 < 0),CONCAT16(-((((v28 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v28 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v28 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v28 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v28 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v28 as u64) >> 8) as u8) < b'\0'),-((v28 as u8) < b'\0'))))))));
          if v47 == 0 {
            v28 = 8;
            loop {
              v44 = v44 + v28 & v36;
              v54 = *((v39 as i64 + v44) as *mut i64);
              v47 = CONCAT17(-(v54 < 0),CONCAT16(-((((v54 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v54 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v54 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v54 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v54 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v54 as u64) >> 8) as u8) < b'\0'),-((v54 as u8) < b'\0'))))))));
              v28 += 8;
              if !(v47 == 0) {
                break;
              }
            }
          }
          v47 = (v47 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v47 & 0x5555555555555555) << 1;
          v47 = (v47 & 0xcccccccccccccccc) >> 2 | (v47 & 0x3333333333333333) << 2;
          v47 = (v47 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v47 & 0xf0f0f0f0f0f0f0f) << 4;
          v47 = (v47 & 0xff00ff00ff00ff00) >> 8 | (v47 & 0xff00ff00ff00ff) << 8;
          v47 = (v47 & 0xffff0000ffff0000) >> 0x10 | (v47 & 0xffff0000ffff) << 0x10;
          v47 = v44 + ((LZCOUNT(v47 >> 0x20 | v47 << 0x20) as u64) >> 3) & v36;
          v44 = *((v39 as i64 + v47) as *mut u8) as u64;
          if b'\0' <= *((v39 as i64 + v47) as *mut u8) {
            v28 = *v39;
            v44 = CONCAT17(-(v28 < 0),CONCAT16(-((((v28 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v28 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v28 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v28 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v28 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v28 as u64) >> 8) as u8) < b'\0'),-((v28 as u8) < b'\0'))))))));
            v44 = (v44 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v44 & 0x5555555555555555) << 1;
            v44 = (v44 & 0xcccccccccccccccc) >> 2 | (v44 & 0x3333333333333333) << 2;
            v44 = (v44 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v44 & 0xf0f0f0f0f0f0f0f) << 4;
            v44 = (v44 & 0xff00ff00ff00ff00) >> 8 | (v44 & 0xff00ff00ff00ff) << 8;
            v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
            v47 = (LZCOUNT(v44 >> 0x20 | v44 << 0x20) as u64) >> 3;
            v44 = *((v39 as i64 + v47) as *mut u8) as u64;
          }
          *((v39 as i64 + v47) as *mut u8) = SUB161(v81._0_16_,0xf) >> 1;
          *((v39 as i64 + (v47 - 8 & v36) + 8) as *mut u8) = SUB161(v81._0_16_,0xf) >> 1;
          v39 = &mut v39[v47 * -7];
          v39[-7] = CONCAT44(v17[1],v17[0]);
          *(&mut v39[-6] as *mut u8) = v27[0];
          *((v39 as i64 + -0x2f) as *mut u32) = v15;
          *((v39 as i64 + -0x2c) as *mut i32) = v78;
          v39[-5] = v79 as i64;
          v39[-4] = v80 as i64;
          v39[-3] = 0;
          v39[-2] = 8;
          v39[-1] = 0;
          v57._0_8_ = *((v81._0_8_ + 0x10) as *mut i64) - (v44 & 1);
          v57._8_8_ = *((v81._0_8_ + 0x18) as *mut i64) + 1;
          *((v81._0_8_ + 0x10) as *mut [u8; 16]) = v57._0_16_;
        }
        else {
          v39 = v79;
        }
        __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channeluECs8hsSsqM5tuH_9delta_app(v17,1);
        v12 = v80;
        v4._4_4_ = v17[1];
        v4._0_4_ = v17[0];
        v4[8] = v27[0];
        v4[9] = v27[1];
        v4[10] = v27[2];
        v4[0xb] = v27[3];
        v4._12_4_ = v78;
        v25._0_8_ = v79 as u64;
        v28 = v39[-1];
        if v28 == v39[-3] {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb();
        }
        v50 = (v39[-2] + v28 * 0x18) as *mut [u8; 16];
        *v50 = v4._0_16_;
        *(v50[1] as *mut u64) = v25._0_8_;
        v39[-1] = v28 + 1;
        __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewEINtB3_10ContextExtB1k_E21observe_delta_changesNCNCNvMB1m_B1k_3news1_0s0_0EB1o_(&mut v32[2],v11,v12);
        __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewEINtB3_10ContextExtB1k_E21observe_delta_changesNCNCNvMB1m_B1k_3news1_0s1_0EB1o_(&mut v32[3],v11,__RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEE7changesCs8hsSsqM5tuH_9delta_app(&mut v51[0x68],&mut v49[3]));
        v10._8_8_ = v103;
        v10._0_8_ = v18;
        v9._1_2_ = v96;
        v9[0] = v19;
        v9._3_4_ = v97;
        v9[7] = v98;
        v9._8_8_ = v24;
        *v32 = v10._0_16_;
        v32[1] = v9._0_16_;
        __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(v20);
        if ((v88 != 0 && (v89 != 0)) && (v28 = v89 * 0x21 + 0x29, v28 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88 + v89 * -0x20 + -0x20,v28,8);
        }
        v49[2] = v49[2] + 1;
        __RINvNtCsaMBZRxWanwt_11local_turns9subagents34observe_attached_subagent_statusesNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewNCNvMB1h_B1f_3news2_0EB1j_(v11);
        v5._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v52 + 0x28,v21,v66);
        v48 = SUB168(v5._0_16_,0);
        if v48 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1010af4bc */ panic!("kuna: unstructured goto to label_1010af4bc");
        }
        (**((SUB168(v5._0_16_,8) + 0x18) as *mut *mut *const ()))(v20);
        if v84 != 0x882ba23dc1d0bb as *mut u64 || CONCAT44(v20[1],v20[0]) != 0x3c1063ddb4a9fd19 {
          /* kuna: unstructured goto to label_1010af4bc */ panic!("kuna: unstructured goto to label_1010af4bc");
        }
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,&mut v48[0x1460]);
        *((v52 + 0x568) as *mut i64) = *((v52 + 0x568) as *mut i64) + 1;
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCshzuFTmcpo2a_17editor_search_bar9SearchBarECs8hsSsqM5tuH_9delta_app(&mut v19,v52 + 0x28);
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,&mut v19);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v27,&mut v19);
        v17[1] = ((v52 as u64) >> 0x20) as i32;
        v17[0] = v52 as i32;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,&mut v15);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
        if v50 != core::ptr::null_mut__ { // branch-flip
          v6._4_4_ = v20[1];
          v6._0_4_ = v20[0];
          v6._8_8_ = v84 as u64;
          v8._8_8_ = v86 as u64;
          v8._0_8_ = v85 as u64;
          *v50 = v6._0_16_;
          v50[1] = v8._0_16_;
          __RNvMs0_CshzuFTmcpo2a_17editor_search_barNtB5_9SearchBar3new(v20,v50,0x10957a900,v17);
          if v79 != 0xffffffffffffffff as *mut i64 {
            v28 = v79[1];
            v79[1] = v28 + -1;
            LORelease();
            if v28 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,0x50,8);
            }
          }
          if *((v52 + 0x148) as *mut i64) != 0 { // branch-flip
            v80 = *((*((v52 + 0x140) as *mut i64) + *((v52 + 0x148) as *mut i64) * 8 + -8) as *mut *mut i32);
          }
          else {
            v80 = core::ptr::null_mut__;
          }
          v81._0_16_ = v4._0_16_;
          v82._0_16_ = v25._0_16_;
          v79 = SUB168(dat_107bba870,8);
          v78 = SUB164(dat_107bba870,4);
          v27._0_4_ = SUB164(dat_107bba870,0);
          v17[0] = 5;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v52,v17);
          __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCshzuFTmcpo2a_17editor_search_bar9SearchBarECs8hsSsqM5tuH_9delta_app(&mut v18,v52 + 0x28,&mut v19,v20);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v52);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u64;
          if v33 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1010af38c */ panic!("kuna: unstructured goto to label_1010af38c");
          }
          v60 = a9;
          v50 = v17 as *mut [u8; 16];
          a2 = v20;
          v5._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewE7observeNtCshzuFTmcpo2a_17editor_search_bar9SearchBarNCNvMBV_BT_3news9_0EBX_(v11,&mut v18);
          v49 = SUB168(v5._0_16_,8);
          v7._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewE12subscribe_inNtCshzuFTmcpo2a_17editor_search_bar9SearchBarNtB25_14SearchBarEventNCNvMBV_BT_3newsa_0EBX_(v11,&mut v18,v60);
          *v33 = SUB168(v5._0_16_,0);
          v33[1] = v49 as u64;
          v33[2] = SUB168(v7._0_16_,0);
          v33[3] = SUB168(v7._0_16_,8);
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,a3);
          v17[1] = ((*a1 as u64) >> 0x20) as i32;
          v17[0] = *a1 as i32;
          v78 = ((a1[1] as u64) >> 0x20) as i32;
          v27._0_4_ = SUB84(a1[1],0);
          v80 = SUB168(*(&mut a1[2] as *mut [u8; 16]),8);
          v79 = SUB168(*(&mut a1[2] as *mut [u8; 16]),0);
          v81._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
          v19 = 0;
          v16 = &mut v15 as *mut u64;
          v4._0_8_ = a2 as [u8; 8];
          v25._0_8_ = &mut v19 as u64;
          v87 = v50;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v52,&mut v15,_editor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0xf,v4,0x109577dc8);
          v48 = a3;
          if v19 & 1 != 0 {
            /* kuna: unstructured goto to label_1010af048 */ panic!("kuna: unstructured goto to label_1010af048");
          }
        }
        else {
// label_1010af38c:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_1010af398:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
          v50 = v32;
// label_1010af3a4:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
          a2 = v51;
// label_1010af3b0:
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109570338);
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_109577ae0);
        v34 = v35;
        v36 = v37;
        v28 = v38;
        v39 = v40;
        v44 = v41;
        v47 = v42;
        v43 = v45;
        v32 = v50;
// label_1010af3c8:
        v54 = 8;
        loop {
          v43 = v43 + v54 & v44;
          v58 = *((v39 as i64 + v43) as *mut i64);
          v46 = CONCAT17(-(v58 < 0),CONCAT16(-((((v58 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v58 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v58 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v58 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v58 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v58 as u64) >> 8) as u8) < b'\0'),-((v58 as u8) < b'\0'))))))));
          v54 += 8;
          if !(v46 == 0) {
            break;
          }
        }
      }
    }
  }
  /* kuna: unstructured goto to label_1010af498 */ panic!("kuna: unstructured goto to label_1010af498");
// label_1010af048:
  if (v20[0] != 0 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v20), v84 != 0xffffffffffffffff as *mut u64)) {
    v28 = v84[1];
    v84[1] = v28 + -1;
    LORelease();
    if v28 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,0x50,8);
    }
  }
  v5._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewE9subscribeNtCsjU9zNRQX3kr_7editor66EditorNtB21_21ScrollPositionChangedNCNvMBV_BT_3news5_0EBX_(v11,&mut v15);
  v7._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewE7observeNtNtCs5yj3heXl1W2_12delta_common14model_registry21LanguageModelRegistryNCNvMBV_BT_3news6_0EBX_(v11,v65);
  v53._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewE9subscribeNtNtCsf6Ugp14WWaS_9delta_app9workspace9WorkspaceNtB21_14WorkspaceEventNCNvMBV_BT_3news7_0EBX_(v11,a3);
  v55._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news8_0EBX_(v11);
  v56._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v52 + 0x28,v1,v2);
  if (SUB168(v56._0_16_,0) != 0 && ((**((SUB168(v56._0_16_,8) + 0x18) as *mut *mut *const ()))(v20), v84 == 0xc9d60661509f9b0 as *mut u64 && CONCAT44(v20[1],v20[0]) == -0x7d03343d044ebdfb)) {
    v84 = CONCAT44(v78,v27._0_4_) as *mut u64;
    v20[1] = v17[1];
    v20[0] = v17[0];
    v86 = v80;
    v85 = v79;
    v88 = SUB168(v81._0_16_,8);
    v87 = SUB168(v81._0_16_,0);
    v30 = __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace11prose_width(SUB168(v56._0_16_,0),v20,v52);
    v56._0_16_ = v59;
    v57._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v52 + 0x28,v1,v2);
    if (SUB168(v57._0_16_,0) != 0 && ((**((SUB168(v57._0_16_,8) + 0x18) as *mut *mut *const ()))(v20), v84 == 0xc9d60661509f9b0 as *mut u64 && CONCAT44(v20[1],v20[0]) == -0x7d03343d044ebdfb)) {
      v84 = CONCAT44(v78,v27._0_4_) as u64;
      v20[1] = v17[1];
      v20[0] = v17[0];
      v86 = v80;
      v85 = v79;
      v88 = SUB168(v81._0_16_,8);
      v87 = SUB168(v81._0_16_,0);
      v29 = __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace14prose_centered(SUB168(v57._0_16_,0),v20,v52);
      memcpy(a0,v51,0x1420);
      v60 = a1[1];
      v61 = a1[2];
      v62 = a1[3];
      *((a0 as i64 + 0x1450) as *mut u64) = *a1;
      *((a0 as i64 + 0x1458) as *mut u64) = v60;
      *((a0 as i64 + 0x1460) as *mut u64) = v61;
      *((a0 as i64 + 0x1468) as *mut u64) = v62;
      v60 = a1[5];
      *((a0 as i64 + 0x1470) as *mut u64) = a1[4];
      *((a0 as i64 + 0x1478) as *mut u64) = v60;
      *((a0 as i64 + 0x1480) as *mut u64) = a1[6];
      *((a0 as i64 + 0x1488) as *mut u64) = CONCAT44(v66,v21);
      *((a0 as i64 + 0x1490) as *mut u64) = v67;
      *((a0 as i64 + 0x1498) as *mut u64) = v68;
      *((a0 as i64 + 0x14a0) as *mut u64) = v69;
      *((a0 as i64 + 0x14a8) as *mut u64) = v18;
      *((a0 as i64 + 0x14b0) as *mut u64) = v103;
      *((a0 as i64 + 0x14b8) as *mut u64) = v104;
      *((a0 as i64 + 0x14c0) as *mut u64) = v105;
      v60 = *(&mut a3[8] as *mut u64);
      v61 = *(&mut a3[0x10] as *mut u64);
      v62 = *(&mut a3[0x18] as *mut u64);
      *((a0 as i64 + 0x14c8) as *mut u64) = *(a3 as *mut u64);
      *((a0 as i64 + 0x14d0) as *mut u64) = v60;
      *((a0 as i64 + 0x14d8) as *mut u64) = v61;
      *((a0 as i64 + 0x14e0) as *mut u64) = v62;
      v62 = a5[1];
      v60 = a5[2];
      v61 = a5[3];
      *((a0 as i64 + 0x14e8) as *mut u64) = *a5;
      *((a0 as i64 + 0x14f0) as *mut u64) = v62;
      *((a0 as i64 + 0x14f8) as *mut u64) = v60;
      *((a0 as i64 + 0x1500) as *mut u64) = v61;
      v62 = v65[1];
      v60 = v65[2];
      v61 = v65[3];
      *((a0 as i64 + 0x1508) as *mut u64) = *v65;
      *((a0 as i64 + 0x1510) as *mut u64) = v62;
      *((a0 as i64 + 0x1518) as *mut u64) = v60;
      *((a0 as i64 + 0x1520) as *mut u64) = v61;
      *((a0 as i64 + 0x1528) as *mut *mut i64) = v64;
      *((a0 as i64 + 0x1540) as *mut u64) = v72;
      *((a0 as i64 + 0x1548) as *mut u64) = v73;
      *((a0 as i64 + 0x1530) as *mut u64) = v23;
      *((a0 as i64 + 0x1538) as *mut u64) = v71;
      *((a0 as i64 + 0x1560) as *mut u64) = v75;
      *((a0 as i64 + 0x1568) as *mut u64) = v76;
      *((a0 as i64 + 0x1550) as *mut u64) = v26;
      *((a0 as i64 + 0x1558) as *mut u64) = v74;
      *((a0 as i64 + 0x1618) as *mut u32) = v30;
      *((a0 as i64 + 0x161c) as *mut i32) = SUB164(v56._0_16_,0);
      *((a0 as i64 + 0x1620) as *mut u8) = v29;
      *((a0 as i64 + 0x1621) as *mut u16) = 0;
      v60 = v63[5];
      v56._0_16_ = *(&mut v63[6] as *mut [u8; 16]);
      *((a0 as i64 + 0x1590) as *mut u64) = v63[4];
      *((a0 as i64 + 0x1598) as *mut u64) = v60;
      v60 = *v63;
      v61 = v63[1];
      v62 = v63[3];
      *((a0 as i64 + 0x1580) as *mut u64) = v63[2];
      *((a0 as i64 + 0x1588) as *mut u64) = v62;
      *((a0 as i64 + 0x1570) as *mut u64) = v60;
      *((a0 as i64 + 0x1578) as *mut u64) = v61;
      v60 = v63[8];
      v61 = v63[9];
      v57._0_16_ = *(&mut v63[10] as *mut [u8; 16]);
      *((a0 as i64 + 0x15d0) as *mut u64) = v63[0xc];
      *((a0 as i64 + 0x15c0) as *mut [u8; 16]) = v57._0_16_;
      *((a0 as i64 + 0x15b0) as *mut u64) = v60;
      *((a0 as i64 + 0x15b8) as *mut u64) = v61;
      *((a0 as i64 + 0x15a0) as *mut [u8; 16]) = v56._0_16_;
      *((a0 as i64 + 0x1624) as *mut u8) = a8;
      *((a0 as i64 + 0x1420) as *mut u64) = 4;
      *((a0 as i64 + 0x1428) as *mut *mut [u8; 16]) = v32;
      *((a0 as i64 + 0x1430) as *mut [u8; 16]) = dat_107bba710;
      *((a0 as i64 + 0x1440) as *mut *mut u64) = v33;
      *((a0 as i64 + 0x1448) as *mut u64) = 2;
      *((a0 as i64 + 0x15d8) as *mut i64) = SUB168(v5._0_16_,0);
      *((a0 as i64 + 0x15e0) as *mut i64) = SUB168(v5._0_16_,8);
      *((a0 as i64 + 0x15e8) as *mut i64) = SUB168(v7._0_16_,0);
      *((a0 as i64 + 0x15f0) as *mut i64) = SUB168(v7._0_16_,8);
      *((a0 as i64 + 0x15f8) as *mut i64) = SUB168(v53._0_16_,0);
      *((a0 as i64 + 0x1600) as *mut i64) = SUB168(v53._0_16_,8);
      *((a0 as i64 + 0x1608) as *mut i64) = SUB168(v55._0_16_,0);
      *((a0 as i64 + 0x1610) as *mut i64) = SUB168(v55._0_16_,8);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v15);
      if v101 == -1 {
        return;
      }
      v28 = *((v101 + 8) as *mut i64);
      *((v101 + 8) as *mut i64) = v28 + -1;
      LORelease();
      if v28 != 1 {
        return;
      }
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,0x50,8);
      return;
    }
  }
// label_1010af498:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x1f,0x10956fe30);
// label_1010af4bc:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x2b,0x10956fe30);
  (*(SoftwareBreakpoint(1,0x1010af4e4) as *mut *const ()))();
  return;
}