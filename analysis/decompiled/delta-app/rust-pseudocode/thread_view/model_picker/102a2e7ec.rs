// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::model_picker::ModelPicker>::preference_selector
// Address: 0x102a2e7ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8IpwkmZUuEM_11thread_view12model_pickerNtB2_11ModelPicker19preference_selector(mut a0: u64, mut a1: *mut struct_16, mut a2: *mut [u8; 16], mut a3: u8, mut a4: *mut u64, mut a5: *mut u64, mut a6: u64, mut a7: u64)
{
  let mut v1: *mut u64; // stack - 0x340 | x21
  let mut v2: [u8; 1328]; // stack - 0x958
  let mut v3: [u8; 8]; // stack - 0x11c0
  let mut v4: u64; // d0 | stack - 0x1a28
  let mut v5: *mut i64; // q0 | stack - 0x1a20 | stack - 0xc08 | x8
  let mut v6: i64; // d0 | stack - 0xf0
  let mut v7: i64; // d0 | stack - 0xa78 | stack - 0xf0 | x8
  let mut v8: *mut i64; // q0 | stack - 0xa70 | stack - 0xe8 | w8 | x8
  let mut v9: *mut i64; // d1 | stack - 0xa68 | stack - 0xe0 | x8
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x90
  let mut v11: i64; // tmp_ldxn | x8
  let mut v12: *mut [u8; 16]; // stack - 0x348 | x0 | x1 | x26 | x27 | x28
  let mut v13: *mut [u8; 16]; // stack - 0x348 | x27
  let mut v14: u64; // d1 | q0
  let mut v15: struct_16; // q1
  let mut v16: u64; // d1 | q1
  let mut v17: u64; // q1
  let mut v18: *mut i64; // q0 | stack - 0x1a20
  let mut v19: u64; // stack - 0x1a18 | x8
  let mut v20: u8; // stack - 0x11b8
  let mut v21: *mut u8; // stack - 0x11b0
  let mut v22: u64; // stack - 0x11a8
  let mut v23: *mut [u8; 16]; // stack - 0x1198 | x0 | x26
  let mut v24: u64; // stack - 0x1190
  let mut v25: *mut u64; // stack - 0x1188 | x0
  let mut v26: u64; // stack - 0x1180
  let mut v27: u64; // stack - 0x1178
  let mut v28: u64; // stack - 0x1170
  let mut v29: u32; // stack - 0x1160
  let mut v30: u64; // d0 | ram 0x107397d08 | stack - 0x115c
  let mut v31: u16; // stack - 0x1154
  let mut v32: u8; // stack - 0x1152
  let mut v33: u64; // stack - 0x1060
  let mut v34: u64; // d0 | stack - 0x1a28 | stack - 0xc10 | w8
  let mut v35: u64; // stack - 0x1a18 | stack - 0xc00 | x8
  let mut v36: u64; // q1 | stack - 0xa60 | stack - 0xd8
  let mut v37: u64; // d0 | stack - 0xa58
  let mut v38: u64; // q0 | stack - 0xa50 | stack - 0xc8
  let mut v39: u64; // d1 | stack - 0xa48 | stack - 0xc0
  let mut v40: u64; // q1 | stack - 0xa40 | stack - 0xb8
  let mut v41: u64; // d0 | stack - 0xa38 | stack - 0xb0
  let mut v42: u64; // q0 | stack - 0xa30
  let mut v43: u64; // d1 | stack - 0xa0 | stack - 0xa28
  let mut v44: u64; // q1 | stack - 0x98 | stack - 0xa20
  let mut v45: u64; // stack - 0x428
  let mut v46: u64; // stack - 0x418
  let mut v47: u64; // stack - 0x410
  let mut v48: u64; // stack - 0x408
  let mut v49: u32; // stack - 0x400
  let mut v50: u32; // stack - 0x3f8
  let mut v51: u8; // stack - 0x3d8
  let mut v52: u8; // stack - 0x3d0
  let mut v53: u8; // stack - 0x3c8
  let mut v54: *mut u8; // stack - 0x3c0
  let mut v55: u64; // stack - 0x3b8
  let mut v56: u8; // stack - 0x3a8
  let mut v57: u8; // stack - 0x390
  let mut v58: u8; // stack - 0x378
  let mut v59: u8; // stack - 0x360
  let mut v60: *mut [u8; 16]; // stack - 0x348 | x0 | x27 | x28
  let mut v61: *mut u64; // stack - 0x340 | x21
  let mut v62: u64; // stack - 0x338
  let mut v63: u64; // stack - 0x328
  let mut v64: u64; // stack - 0x318
  let mut v65: u64; // stack - 0x308
  let mut v66: u64; // stack - 0x300
  let mut v67: u64; // stack - 0x2f8
  let mut v68: u64; // stack - 0x2f0
  let mut v69: u64; // stack - 0x2e8
  let mut v70: u64; // stack - 0x2e0
  let mut v71: u64; // stack - 0x2d8
  let mut v72: u32; // stack - 0x2d0
  let mut v73: u32; // stack - 0x2bc
  let mut v74: u32; // stack - 0x2a8
  let mut v75: u8; // stack - 0x2a4
  let mut v76: u8; // stack - 0x290
  let mut v77: u64; // d0 | ram 0x106fee0c0 | stack - 0x27c
  let mut v78: u64; // stack - 0x270
  let mut v79: u64; // stack - 0x210
  let mut v80: u32; // stack - 0x1b0
  let mut v81: u32; // stack - 0x1a8
  let mut v82: u32; // stack - 0x158
  let mut v83: u64; // d0 | stack - 0x150 | stack - 0x90
  let mut v84: u64; // q0 | stack - 0x148 | stack - 0x88
  let mut v85: i64; // stack - 0x140 | stack - 0x80 | x8
  let mut v86: u32; // stack - 0x120
  let mut v87: u32; // stack - 0x10c
  let mut v88: u16; // stack - 0xf7
  let mut v89: *mut i64; // q0 | stack - 0xe8
  let mut v90: *mut i64; // d1 | stack - 0xe0
  let mut v91: u64; // q1 | stack - 0xd8
  let mut v92: u32; // stack - 0xd0
  let mut v93: u32; // stack - 0xcc
  let mut v94: u64; // q0 | stack - 0xc8
  let mut v95: u64; // d1 | stack - 0xc0
  let mut v96: u64; // q1 | stack - 0xb8
  let mut v97: u64; // d0 | stack - 0xb0
  let mut v98: u32; // stack - 0xa8
  let mut v99: u32; // stack - 0xa4
  let mut v100: u64; // d1 | stack - 0xa0
  let mut v101: u64; // q1 | stack - 0x98
  let mut v102: i64; // stack - 0x80 | x8
  
  v33 = 0;
  v13 = v2 as *mut [u8; 16];
  if (*a2)[0] == 0x19 {
    /* kuna: unstructured goto to label_102a2ec90 */ panic!("kuna: unstructured goto to label_102a2ec90");
  }
  v10._0_16_ = *a2;
  v102 = *(a2[1] as *mut i64);
  v12 = v13;
  loop {
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v2,s_10963c700);
    v52 = 2;
    v53 = 0x18;
    v54 = _model_preference_triggerModelcalled__Result::unwrap____on_an__Err__value_;
    v55 = 0x18;
    v75 = 5;
    v76 = 0xff;
    v72 = 0;
    v73 = 0;
    v49 = 0xffffffff;
    v50 = 0xffffffff;
    v45 = 0;
    v74 = 0x1010101;
    v56 = 0xff;
    v57 = 0xff;
    v58 = 0xff;
    v59 = 0xff;
    v60 = core::ptr::null_mut__;
    v62 = 0;
    v77 = dat_106fee0c0;
    v63 = 0;
    v64 = 0;
    v46 = 0;
    v47 = 8;
    v48 = 0;
    v65 = 0;
    v66 = 0;
    v67 = 0;
    v68 = 0;
    v69 = 0;
    v70 = 0;
    v71 = 0;
    v51 = 2;
    v83 = v10._0_8_;
    v84 = v10._8_8_;
    v85 = v102;
    v86 = 0xffffffff;
    v82 = 0xffffffff;
    v12[0x82][0] = 0xff;
    v87 = 0xffffffff;
    v78 = 0xffffffffffffffff;
    v79 = 0xffffffffffffffff;
    v81 = 0xffffffff;
    v12[0x86][0] = 1;
    v80 = 0;
    v88 = 0;
    memcpy(v3,v2,0x6e8);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v4,_Modelcalled__Result::unwrap____on_an__Err__value_,5);
    if (v34 as u8 != 0xff && (0x19 <= (v34 as u8))) {
      v11 = *v5;
      *v5 = v11 + -1;
      LORelease();
      if v11 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v5);
      }
    }
    v34 = v4;
    v5 = v18;
    v35 = v19;
    memcpy(v2,v3,0x6e8);
    v1 = v61;
    v13 = v60;
    v12[0x6b][4] = 2;
    v12[0x6e][0] = 1;
    v12[0x6d][0xc] = a3;
    v12[0x86][1] = 1;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
    if v12 != core::ptr::null_mut__ { // branch-flip
      *v12 = *a2;
      *(v12[1] as *mut i64) = *(a2[1] as *mut i64);
      if v13 != core::ptr::null_mut__ {
        if *v1 as *mut *const () != core::ptr::null_mut__ {
          (*(*v1 as *mut *const ()))(v13);
        }
        if v1[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v1[1],v1[2]);
        }
      }
      v60 = v12;
      v61 = 0x109657870 as *mut u64;
      memcpy(v3,v2,0x868);
      __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v6,0x3b);
      v98 = 0x3f400000;
      v92 = 0xe;
      if v7 != -1 {
        if (v7 != 0 && (v7 == 1)) {
          v11 = *v8;
          *v8 = v11 + -1;
          LORelease();
          if v11 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs82bWklYMk3w_3std4path4PathE9drop_slowCs4Xl2xw3ZkfK_11zeta_prompt(&mut v8);
          }
        }
        else if 0x19 <= (v8 as u8) {
          v11 = *v9;
          *v9 = v11 + -1;
          LORelease();
          if v11 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v9);
          }
        }
      }
      v37 = CONCAT44(v93,v92);
      v38 = v94;
      v39 = v95;
      v40 = v96;
      v42 = CONCAT44(v99,v98);
      v41 = v97;
      v43 = v100;
      v44 = v101;
      v7 = v6;
      v8 = v89;
      v9 = v90;
      v36 = v91;
      memcpy(&mut v4,v3,0x868);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x878,8) as *mut [u8; 16];
      v12 = &mut v7 as *mut [u8; 16];
      if a2 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102a2ec78 */ panic!("kuna: unstructured goto to label_102a2ec78");
      }
      memcpy(a2,&mut v4,0x868);
      *((a2[0x86] as i64 + 8) as *mut i64) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8) as *mut u64;
      if v25 != core::ptr::null_mut__ {
        v14 = *a4;
        v16 = a4[1];
        *v25 = 1;
        v25[1] = 1;
        v25[2] = v14;
        v25[3] = v16;
        v14 = a5[1];
        v16 = a5[2];
        v17 = a5[3];
        v25[7] = *a5;
        v25[8] = v14;
        v25[9] = v16;
        v25[10] = v17;
        v14 = (*a1).field_0x8;
        v15 = a1[1];
        v25[0xb] = (*a1).field_0x0;
        v25[0xc] = v14;
        v25[4] = a4[2];
        v25[5] = a6;
        v25[6] = a7;
        *(&mut v25[0xd] as *mut struct_16) = v15;
        *(&mut v25[0xf] as *mut u8) = a3;
        v3[0] = 2;
        v20 = 0x18;
        v21 = _model_preference_pickermodel_preference_triggerModelcalled__Result::unwrap____on_an__Err__value_;
        v22 = 0x17;
        v23 = a2;
        v24 = 0x109653f60;
        v26 = 0x109653f00;
        v28 = 0;
        v27 = 0;
        v29 = 1;
        v30 = dat_107397d08;
        v31 = 0x100;
        v32 = 0xff;
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components12popover_menu11PopoverMenuNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEB1Y_(a0,v3);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
      v12 = a2;
// label_102a2ec78:
      a2 = v12;
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x878);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x80);
// label_102a2ec90:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v10,a2);
    v12 = v13;
  }
}
