// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::agent_profile_migration::apply_import
// Address: 0x104ab8e88; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings23agent_profile_migration12apply_import(mut a0: *mut (), mut a1: *mut i64) -> u64 // early-return
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut *mut u64; // x26 | x27 | x8
  let mut v3: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x360 | x21 | x26 | x8
  let mut v4: *mut *mut *mut *mut *mut u64; // stack - 0x340 | stack - 0x350 | x2 | x21 | x8
  let mut v5: i64; // x28 | x8
  let mut v6: *mut *mut *mut *mut *mut *mut u64; // stack - 0x380 | x2 | x23 | x8
  let mut v7: i64; // stack - 0x340 | stack - 0x6c0 | x8
  let mut v8: *mut *mut *mut *mut *mut u64; // x8
  let mut v9: *mut u64; // x2 | x8
  let mut v10: *mut *mut *mut *mut *mut *mut u64; // x8
  let mut v11: u8; // w9
  let mut v12: u16; // w19 | w23 | w24 | w25 | w26 | w28
  let mut v13: [u8; 16]; // q0
  let mut v14: [u8; 16]; // stack - 0x328
  let mut v15: [u8; 16]; // stack - 0x328
  let mut v16: *mut *mut *mut u64; // stack - 0x320
  let mut v17: *mut *mut *mut u64; // stack - 0x338 | x24 | x26
  let mut v18: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x378 | x19 | x25 | x28
  let mut v19: [u8; 176]; // stack - 0x680
  let mut v20: u64; // stack - 0x3f0 | x9
  let mut v21: *mut *mut *mut *mut *mut u64; // d0 | stack - 0x330 | stack - 0x340 | stack - 0x350 | x11 | x21 | x8 | x9
  let mut v22: *mut *mut u64; // stack - 0x690 | stack - 0xc0 | x10 | x19 | x22 | x9
  let mut v23: *mut *mut *mut *mut u64; // d0 | stack - 0x3b8 | stack - 0x3d8 | x1 | x11 | x8 | x9
  let mut v24: i64; // stack - 0x88 | x25
  let mut v25: *mut i64; // stack - 0x3e8 | stack - 0xa8 | x20 | x8
  let mut v26: *mut *mut *mut *mut *mut *mut u64; // stack - 0x380 | stack - 0x3a0 | stack - 0x3c0 | x1 | x10
  let mut v27: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x4e8 | x25 | x26
  let mut v28: [u8; 16]; // q0 | stack - 0x390 | stack - 0x3d0 | stack - 0x568
  let mut v29: i32; // w0
  let mut v30: i64; // stack - 0x698 | stack - 0x80 | x0 | x1 | x19 | x21 | x27 | x8
  let mut v31: *mut *mut u64; // stack - 0x690 | stack - 0xc0 | x0 | x10 | x19 | x21 | x9
  let mut v32: u64; // stack - 0x398 | stack - 0x6a0 | stack - 0xb0 | x0 | x19 | x8
  let mut v33: *mut *mut *mut *mut u64; // stack - 0x350 | stack - 0x6a0 | x1 | x8 | x9
  let mut v34: *mut *mut u64; // x26 | x27 | x8
  let mut v35: *mut *mut *mut *mut *mut *mut *mut u64; // x21 | x26 | x8
  let mut v36: i64; // stack - 0x328 | stack - 0x6b0 | x11 | x8
  let mut v37: i64; // stack - 0x6b8 | stack - 0x78 | x12 | x8
  let mut v38: *mut *mut u64; // stack - 0x330 | stack - 0x348 | stack - 0xc0 | x19 | x22
  let mut v39: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x378 | x19 | x28
  let mut v40: *mut i64; // stack - 0x3e8 | stack - 0xa0 | x20 | x8
  let mut v41: *mut i64; // stack - 0xa0 | x20 | x8
  let mut v42: *mut *mut *mut *mut *mut u64; // stack - 0x340 | stack - 0x350 | stack - 0xb8 | x20 | x21
  let mut v43: *mut u8; // x22 | x8 | x9
  let mut v44: *mut *mut *mut u64; // stack - 0x348 | stack - 0x388 | stack - 0x6a8 | x10 | x22 | x8
  let mut v45: *mut i64; // stack - 0x6d0 | stack - 0x90 | x23
  let mut v46: i64; // x0 | x23
  let mut v47: *mut *mut *mut u64; // stack - 0x320 | stack - 0x338 | stack - 0x390 | stack - 0x570 | stack - 0x6d8 | x10 | x20 | x23 | x24 | x9
  let mut v48: *mut *mut *mut *mut *mut *mut u64; // stack - 0x338 | stack - 0x380 | stack - 0x3c0 | stack - 0x6c8 | x1 | x23 | x24
  let mut v49: *mut *mut *mut u64; // stack - 0x338 | x24
  let mut v50: *mut *mut *mut *mut *mut *mut u64; // stack - 0x380 | stack - 0x4e0 | x24 | x27
  let mut v51: i64; // stack - 0x540 | stack - 0x88 | x0 | x1 | x19 | x20 | x24 | x25 | x27
  let mut v52: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x330 | stack - 0x370 | stack - 0x388 | stack - 0x3b8 | stack - 0x4e8 | stack - 0x690 | x0 | x19 | x25 | x26 | x8
  let mut v53: u64; // stack - 0x530 | stack - 0x700 | x8 | x9
  let mut v54: i64; // stack - 0x540 | stack - 0x6f8 | x1 | x9
  let mut v55: u64; // stack - 0x538 | stack - 0x6f0 | x0 | x8
  let mut v56: *mut *mut *mut *mut *mut u64; // stack - 0x340 | stack - 0x688 | stack - 0xb8 | x8 | x9
  let mut v57: *mut *mut *mut u64; // stack - 0x340 | stack - 0x5d0 | x8
  let mut v58: *mut *mut *mut u64; // stack - 0x338 | stack - 0x5c8 | x9
  let mut v59: *mut *mut *mut u64; // stack - 0x5c0 | x10
  let mut v60: *mut *mut *mut u64; // stack - 0x570 | stack - 0x6d8 | x10 | x9
  let mut v61: [u8; 16]; // q0 | stack - 0x568
  let mut v62: *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x558
  let mut v63: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x550
  let mut v64: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x548 | x9
  let mut v65: i64; // stack - 0x540 | x1
  let mut v66: u64; // stack - 0x538 | x0
  let mut v67: u64; // stack - 0x530 | x9
  let mut v68: *mut *mut *mut *mut *mut *mut u64; // stack - 0x4e0 | x24 | x27
  let mut v69: *mut i64; // stack - 0x3e8 | stack - 0xa0 | x20 | x8
  let mut v70: i64; // stack - 0x3e0 | x10
  let mut v71: u64; // q0 | stack - 0x3d0
  let mut v72: *mut *mut u64; // stack - 0x3a8 | stack - 0x3c8 | stack - 0x690 | stack - 0xc0 | x10 | x9
  let mut v73: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x378 | stack - 0x3b8 | x0
  let mut v74: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x370 | stack - 0x3b0 | x8
  let mut v75: *mut *mut u64; // stack - 0x3a8 | stack - 0x3c8 | stack - 0x690 | stack - 0xc0 | x10 | x8 | x9
  let mut v76: *mut *mut *mut *mut *mut u64; // stack - 0x3a0 | stack - 0x698 | stack - 0xb8 | x11 | x8
  let mut v77: i64; // stack - 0x398 | stack - 0x6a0 | stack - 0xb0 | x8
  let mut v78: *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x380 | stack - 0x4e0 | stack - 0x558 | x23 | x24 | x27
  let mut v79: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x378 | stack - 0x550 | x19 | x28
  let mut v80: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x4e8 | stack - 0x548 | stack - 0x688 | x25 | x26 | x8 | x9
  let mut v81: u64; // stack - 0x368
  let mut v82: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x360 | stack - 0x378 | x19 | x25 | x28
  let mut v83: *mut *mut *mut u64; // q0 | stack - 0x348
  let mut v84: [u8; 16]; // q1 | stack - 0x338 | stack - 0x340 | stack - 0x350 | stack - 0x5c8 | stack - 0x688 | stack - 0xb8 | x20 | x21 | x23 | x24 | x8 | x9
  let mut v85: [u8; 16]; // q0 | stack - 0x328 | stack - 0x330 | stack - 0x6b0 | x11 | x8
  let mut v86: *mut *mut *mut u64; // d0 | stack - 0x320 | stack - 0x338 | x23 | x24 | x26
  let mut v87: *mut *mut *mut u64; // q0 | stack - 0x318 | stack - 0x338 | stack - 0x5c8 | x9
  let mut v88: *mut *mut *mut u64; // d0 | stack - 0x310 | stack - 0x5c0 | x10
  let mut v89: *mut *mut *mut u64; // q0 | stack - 0x308
  let mut v90: *mut *mut *mut u64; // d0 | stack - 0x300
  let mut v91: *mut *mut *mut u64; // q0 | stack - 0x2f8
  let mut v92: *mut *mut *mut u64; // d0 | stack - 0x2f0
  let mut v93: *mut *mut *mut u64; // q0 | stack - 0x2e8
  let mut v94: *mut *mut *mut u64; // d0 | stack - 0x2e0
  let mut v95: *mut *mut *mut u64; // q0 | stack - 0x2d8
  let mut v96: *mut *mut *mut u64; // d0 | stack - 0x2d0
  let mut v97: *mut *mut *mut u64; // q0 | stack - 0x2c8
  let mut v98: *mut *mut *mut u64; // d0 | stack - 0x2c0
  let mut v99: *mut *mut *mut u64; // q0 | stack - 0x2b8
  let mut v100: *mut *mut *mut u64; // d0 | stack - 0x2b0
  let mut v101: *mut *mut *mut u64; // q0 | stack - 0x2a8
  let mut v102: *mut *mut *mut *mut *mut u64; // stack - 0x698 | stack - 0xb8 | x11 | x20 | x8
  let mut v103: u64; // stack - 0x6a0 | stack - 0xb0 | x8
  let mut v104: *mut i64; // stack - 0x3e8 | stack - 0xa0 | x20 | x8
  let mut v105: u64; // stack - 0x3f0 | stack - 0x98 | x8 | x9
  let mut v106: *mut i64; // stack - 0x6d0 | stack - 0x90 | x23
  let mut v107: i64; // stack - 0x698 | stack - 0x80 | x0 | x21 | x8
  let mut v108: i64; // stack - 0x6b8 | stack - 0x78 | x12 | x8
  
  v53 = 0;
  __RNvXs51_Cse8sEpx4w0MC_14delta_settingsNtB6_8SettingsNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,a0);
  v88 = v59;
  v84._0_8_ = v57 as *mut *mut *mut *mut *mut u64;
  v57 = core::ptr::null_mut__;
  v59 = core::ptr::null_mut__;
  if v84._0_8_ == core::ptr::null_mut__ {
    v88 = core::ptr::null_mut__;
  }
  v21 = CONCAT71(0,v84._0_8_ != core::ptr::null_mut__) as *mut *mut *mut *mut u64;
  v83 = core::ptr::null_mut__;
  v84._8_8_ = v58;
  v85._8_8_ = 0;
  v85._0_8_ = v21 as u64;
  v86 = v84._0_8_ as *mut *mut *mut u64;
  v87 = v58;
  v89 = 0x2 as *mut *mut *mut u64;
  v101 = 0x2 as *mut *mut *mut u64;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleOverrideEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtNtNtB6_11collections5btree3map8IntoIterNtNtB6_6string6StringINtB3q_8BTreeMapB45_NtB13_23LegacyModelRoleSettingsEEINtNtB2w_10filter_map9FilterMapIB3o_B45_B4K_ENCNCNvMsb_B13_NtB13_24ModelPreferencesSettings26take_legacy_role_overrides00ENCB64_0EE9from_iterB13_(&mut v20,&mut v21);
  v51 = v65;
  v47 = v60;
  v65 = 0xffffffffffffffff;
  v60 = 0xffffffffffffffff as *mut *mut *mut u64;
  if v47 != 0xffffffffffffffff as *mut *mut *mut u64 { // branch-flip
    v53 = v67;
    v54 = v51;
    v55 = v66;
    v80 = v64;
    v28._0_16_ = v61._0_16_;
    v78 = v62;
    v79 = v63;
  }
  else if ((v51 - 1) as u64) <= 0xfffffffffffffffd {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v51,1);
  }
  v22 = core::ptr::null_mut__;
  v45 = &mut v69[v70 * 10];
  v103 = 0;
  v25 = v69;
  v104 = v69;
  v105 = v20;
  v106 = v45;
  if v70 != 0 {
    v40 = v69;
// label_104ab8fc0:
    v41 = &mut v40[10];
    v51 = *v40;
    v104 = v41;
    if v51 != -1 {
      v30 = v69[1];
      v33 = v69[3] as *mut *mut *mut *mut u64;
      v48 = v69[6] as *mut *mut *mut *mut *mut *mut u64;
      v52 = v69[7] as *mut *mut *mut *mut *mut *mut *mut u64;
      if v33 == 0xffffffffffffffff as *mut *mut *mut *mut u64 {
// label_104ab9208:
        if v51 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v51,1);
        }
        if ((v48 as i64 - 1) as u64) <= 0xfffffffffffffffd {
          /* kuna: unstructured goto to label_104ab8fac */ panic!("kuna: unstructured goto to label_104ab8fac");
        }
        /* kuna: unstructured goto to label_104ab8fb4 */ panic!("kuna: unstructured goto to label_104ab8fb4");
      }
      v37 = v69[2];
      v36 = v69[8];
      v11 = *(&mut v69[9] as *mut u8);
      v44 = v69[4] as *mut *mut *mut u64;
      v7 = v69[5];
      if 2 <= v11 { // branch-flip
        v43 = _workerscouta_mapa_sequenceFromUtf8Errorbyteserrora_Display_implementation_returned_an_error_unexpectedlyError_;
        if v11 != 2 {
          v43 = _reviewerthinkingProfilesagent_mdpersonalcheckoutskill_mdrequestsAdvancedTimelineStartingmoonshotDivergedNoAccessNotInSetNodeDown__;
        }
        v42 = 0x6 as *mut *mut *mut *mut *mut u64;
        if v11 != 2 {
          v42 = 0x8 as *mut *mut *mut *mut *mut u64;
        }
      }
      else {
        if v11 != 0 {
          if v33 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v33,1);
          }
          /* kuna: unstructured goto to label_104ab9208 */ panic!("kuna: unstructured goto to label_104ab9208");
        }
        v43 = _scouta_mapa_sequenceFromUtf8Errorbyteserrora_Display_implementation_returned_an_error_unexpectedlyError_;
        v42 = 0x5 as *mut *mut *mut *mut *mut u64;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v42,1) as *mut *mut u64;
      if v31 != core::ptr::null_mut__ {
        memcpy(v31,v43,v42 as u64);
        v84._0_8_ = v42;
        if v22 != core::ptr::null_mut__ {
          v56 = v102;
          v38 = v22;
          loop {
            v12 = *((v38 as i64 + 0x8a2) as *mut u16);
            v46 = ((v12 as u64) as *mut *mut *mut u64) as i64 * 0x18;
            v49 = 0xffffffffffffffff as *mut *mut *mut u64;
            v34 = &mut v38[0xf3];
            loop {
              v17 = (v12 as u64) as *mut *mut *mut u64;
              v16 = v86;
              if v46 == 0 {
                /* kuna: unstructured goto to label_104ab9104 */ panic!("kuna: unstructured goto to label_104ab9104");
              }
              v2 = &mut v34[3];
              v8 = v34[2] as *mut *mut *mut *mut *mut u64;
              v4 = v42;
              if v8 <= v42 {
                v4 = v8;
              }
              v29 = memcmp(v31,v34[1],v4 as u64);
              v5 = v42 as i64 - v8 as i64;
              if v29 != 0 {
                v5 = v29 as i64;
              }
              v1 = 0 < v5;
              if v5 <= -1 {
                v1 = 0xff;
              }
              v49 = (v49 as i64 + 1) as *mut *mut *mut u64;
              v46 -= 0x18;
              v34 = v2;
              if !(v1 == 0x1) {
                break;
              }
            }
            v17 = v49;
            v16 = v86;
            if v1 == b'\0' {
              v84._0_8_ = v56;
              v85._0_8_ = &mut v22 as u64;
              v21 = 0xffffffffffffffff as *mut *mut *mut *mut *mut u64;
              v83 = v38 as *mut *const ();
              v84._8_8_ = v49;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v42,1);
              /* kuna: unstructured goto to label_104ab914c */ panic!("kuna: unstructured goto to label_104ab914c");
            }
// label_104ab9104:
            v86 = v17;
            if v56 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_104ab9230 */ panic!("kuna: unstructured goto to label_104ab9230");
            }
            v38 = v38[v86 as i64 + 0x115] as *mut *mut u64;
            v56 = (v56 as i64 - 1) as *mut *mut *mut *mut *mut u64;
            v86 = v16;
          }
        }
        v83 = v31 as *mut *const ();
        v84._8_8_ = &mut v22;
        v14._8_8_ = 0;
        v14._0_8_ = v85._8_8_;
        v85._0_16_ = v14._0_16_ << 0x40;
        v21 = v42;
        /* kuna: unstructured goto to label_104ab916c */ panic!("kuna: unstructured goto to label_104ab916c");
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v42);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    /* kuna: unstructured goto to label_104ab9254 */ panic!("kuna: unstructured goto to label_104ab9254");
  }
// label_104ab9254:
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleOverrideENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&mut v25);
  if v47 == 0xffffffffffffffff as *mut *mut *mut u64 {
    /* kuna: unstructured goto to label_104ab944c */ panic!("kuna: unstructured goto to label_104ab944c");
  }
  v72 = SUB168(v28._0_16_,8);
  v71 = SUB168(v28._0_16_,0);
  v73 = v79;
  v26 = v78;
  v23 = v47 as *mut *mut *mut *mut u64;
  v74 = v80;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut *mut u64;
  if v31 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
  }
  *((v31 as i64 + 4) as *mut u16) = 0x7265;
  *(v31 as *mut u32) = 0x6b726f77;
  if v22 != core::ptr::null_mut__ {
    v38 = v22;
    v42 = v102;
    loop {
      v12 = *((v38 as i64 + 0x8a2) as *mut u16);
      v51 = ((v12 as u64) as *mut *mut *mut u64) as i64 * 0x18;
      v47 = 0xffffffffffffffff as *mut *mut *mut u64;
      v34 = &mut v38[0xf3];
      loop {
        if v51 == 0 {
          v47 = (v12 as u64) as *mut *mut *mut u64;
          /* kuna: unstructured goto to label_104ab932c */ panic!("kuna: unstructured goto to label_104ab932c");
        }
        v2 = &mut v34[3];
        v9 = v34[2];
        v30 = 6 - v9 as i64;
        if (0x7 as *mut u64) <= v9 || v30 == 0 {
          v9 = 0x6 as *mut u64;
        }
        v29 = memcmp(v31,v34[1],v9 as u64);
        if v29 != 0 {
          v30 = v29 as i64;
        }
        v1 = 0 < v30;
        if v30 <= -1 {
          v1 = 0xff;
        }
        v47 = (v47 as i64 + 1) as *mut *mut *mut u64;
        v51 -= 0x18;
        v34 = v2;
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        v85._0_8_ = &mut v22 as u64;
        v21 = 0xffffffffffffffff as *mut *mut *mut *mut *mut u64;
        v83 = v38 as *mut *const ();
        v84._0_8_ = v42;
        v84._8_8_ = v47;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,6,1);
        /* kuna: unstructured goto to label_104ab9390 */ panic!("kuna: unstructured goto to label_104ab9390");
      }
// label_104ab932c:
      if v42 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_104ab98d4 */ panic!("kuna: unstructured goto to label_104ab98d4");
      }
      v38 = v38[v47 as i64 + 0x115] as *mut *mut u64;
      v42 = (v42 as i64 - 1) as *mut *mut *mut *mut *mut u64;
    }
  }
  v21 = 0x6 as *mut *mut *mut *mut *mut u64;
  v83 = v31 as *mut *const ();
  v84._8_8_ = &mut v22;
  v84._0_8_ = 0x6 as *mut *mut *mut *mut *mut u64;
  v15._8_8_ = 0;
  v15._0_8_ = v85._8_8_;
  v85._0_16_ = v15._0_16_ << 0x40;
// label_104ab9390:
  v51 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10or_defaultCse8sEpx4w0MC_14delta_settings(&mut v21);
  v21 = &mut v23;
  v83 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v84._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut *mut *mut u64;
  v84._0_8_ = &mut v26 as *mut *mut *mut *mut *mut u64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v25,0x1093626f7,&mut v21);
  v30 = *(*((v51 + 0x60) as *mut [u8; 16]) as *mut i64);
  if 1 <= v30 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v51 + 0x68) as *mut u64),v30,1);
  }
  v13._8_8_ = v104 as u64;
  v13._0_8_ = v25 as u64;
  *((v51 + 0x60) as *mut [u8; 16]) = v13._0_16_;
  *((v51 + 0x70) as *mut u64) = v105;
  if 1 <= *((v51 + 0x78) as *mut i64) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v51 + 0x80) as *mut u64),*((v51 + 0x78) as *mut i64),1);
  }
  *((v51 + 0x78) as *mut i64) = v54;
  *((v51 + 0x80) as *mut u64) = v55;
  *((v51 + 0x88) as *mut u64) = v53;
  if v23 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v23,1);
  }
  if v26 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v26,1);
  }
// label_104ab944c:
  v32 = v103;
  v31 = v22;
  v72 = *a1 as i64;
  v26 = a1[1] as *mut *mut *mut *mut *mut u64;
  v77 = a1[2];
  if v72 == core::ptr::null_mut__ {
    v77 = 0;
  }
  v23 = ((v72 != core::ptr::null_mut__) as u64) as *mut *mut *mut u64;
  v71 = 0;
  v74 = core::ptr::null_mut__;
  v73 = v23 as *mut *mut *mut *mut *mut *mut *mut u64;
  v75 = v72;
  v76 = v26 as *mut *mut *mut *mut *mut u64;
// label_104ab94cc:
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v21,&mut v23);
  if v21 != core::ptr::null_mut__ {
    v47 = v21[v84._0_8_ as i64 * 3 + 0xf3] as *mut *mut *mut u64;
    if v47 != 0xffffffffffffffff as *mut *mut *mut u64 {
      v44 = v21[v84._0_8_ as i64 * 3 + 0xf4] as *mut *mut *mut u64;
      v48 = v21[v84._0_8_ as i64 * 3 + 0xf5] as *mut *mut *mut *mut *mut *mut u64;
      v33 = &mut v21[v84._0_8_ as i64 * 0x16] as *mut *mut *mut *mut u64;
      v94 = v33[0xe];
      v95 = v33[0xf];
      v96 = v33[0x10];
      v97 = v33[0x11];
      v98 = v33[0x12];
      v99 = v33[0x13];
      v100 = v33[0x14];
      v101 = v33[0x15];
      v86 = v33[6];
      v87 = v33[7];
      v88 = v33[8];
      v89 = v33[9];
      v90 = v33[10];
      v91 = v33[0xb];
      v92 = v33[0xc];
      v93 = v33[0xd];
      v21 = *v33 as *mut *mut *mut *mut u64;
      v83 = v33[1] as *mut *mut *mut u64;
      v84._0_16_ = *(&mut v33[2] as *mut [u8; 16]);
      v85._0_16_ = *(&mut v33[4] as *mut [u8; 16]);
      if v27 != core::ptr::null_mut__ {
        v50 = v68;
        v52 = v27;
        loop {
          v12 = *((v52 as i64 + 0x8a2) as *mut u16);
          v51 = ((v12 as u64) as *mut *mut *mut *mut *mut *mut *mut u64) as i64 * 0x18;
          v39 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
          v35 = &mut v52[0xf3];
          loop {
            v18 = (v12 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v3 = v82;
            if v51 == 0 {
              /* kuna: unstructured goto to label_104ab95dc */ panic!("kuna: unstructured goto to label_104ab95dc");
            }
            v3 = &mut v35[3];
            v10 = v35[2];
            v6 = v48;
            if v10 <= v48 {
              v6 = v10;
            }
            v29 = memcmp(v44,v35[1],v6 as u64);
            v30 = v48 as i64 - v10 as i64;
            if v29 != 0 {
              v30 = v29 as i64;
            }
            v1 = 0 < v30;
            if v30 <= -1 {
              v1 = 0xff;
            }
            v39 = (v39 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u64;
            v51 -= 0x18;
            v35 = v3;
            if !(v1 == 0x1) {
              break;
            }
          }
          v18 = v39;
          v3 = v82;
          if v1 == b'\0' {
            v28._8_8_ = v52 as u64;
            v28._0_8_ = 0xffffffffffffffff;
            v78 = v50;
            v79 = v39;
            v80 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
            if v47 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v47,1);
            }
            /* kuna: unstructured goto to label_104ab94c0 */ panic!("kuna: unstructured goto to label_104ab94c0");
          }
// label_104ab95dc:
          v82 = v18;
          if v50 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_104ab9624 */ panic!("kuna: unstructured goto to label_104ab9624");
          }
          v52 = v52[v82 as i64 + 0x115] as *mut *mut *mut *mut *mut *mut *mut u64;
          v50 = (v50 as i64 + -1) as *mut *mut *mut *mut *mut *mut u64;
          v82 = v3;
        }
      }
      v28._8_8_ = v44 as u64;
      v28._0_8_ = v47 as u64;
      v80 = core::ptr::null_mut__;
      v78 = v48;
      v79 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_104ab94c0 */ panic!("kuna: unstructured goto to label_104ab94c0");
    }
  }
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v23);
  if v31 == core::ptr::null_mut__ {
    v32 = 0;
  }
  v23 = ((v31 != core::ptr::null_mut__) as u64) as *mut *mut *mut *mut u64;
  v71 = 0;
  v72 = v31;
  v26 = v102 as *mut *mut *mut *mut *mut *mut u64;
  v74 = core::ptr::null_mut__;
  v75 = v31;
  v76 = v102;
  v73 = v23 as *mut *mut *mut *mut *mut *mut *mut u64;
  v77 = v32;
// label_104ab96b0:
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v21,&mut v23);
  if v21 != core::ptr::null_mut__ {
    v47 = v21[v84._0_8_ as i64 * 3 + 0xf3] as *mut *mut *mut u64;
    if v47 != 0xffffffffffffffff as *mut *mut *mut u64 {
      v44 = v21[v84._0_8_ as i64 * 3 + 0xf4] as *mut *mut *mut u64;
      v48 = v21[v84._0_8_ as i64 * 3 + 0xf5] as *mut *mut *mut *mut *mut *mut u64;
      v33 = &mut v21[v84._0_8_ as i64 * 0x16] as *mut *mut *mut *mut u64;
      v94 = v33[0xe];
      v95 = v33[0xf];
      v96 = v33[0x10];
      v97 = v33[0x11];
      v98 = v33[0x12];
      v99 = v33[0x13];
      v100 = v33[0x14];
      v101 = v33[0x15];
      v86 = v33[6];
      v87 = v33[7];
      v88 = v33[8];
      v89 = v33[9];
      v90 = v33[10];
      v91 = v33[0xb];
      v92 = v33[0xc];
      v93 = v33[0xd];
      v21 = *v33 as *mut *mut *mut *mut u64;
      v83 = v33[1] as *mut *mut *mut u64;
      v84._0_16_ = *(&mut v33[2] as *mut [u8; 16]);
      v85._0_16_ = *(&mut v33[4] as *mut [u8; 16]);
      if v27 != core::ptr::null_mut__ {
        v52 = v27;
        v50 = v68;
        loop {
          v12 = *((v52 as i64 + 0x8a2) as *mut u16);
          v51 = ((v12 as u64) as *mut *mut *mut *mut *mut *mut *mut u64) as i64 * 0x18;
          v39 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
          v35 = &mut v52[0xf3];
          loop {
            v18 = (v12 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v3 = v82;
            if v51 == 0 {
              /* kuna: unstructured goto to label_104ab97c0 */ panic!("kuna: unstructured goto to label_104ab97c0");
            }
            v3 = &mut v35[3];
            v10 = v35[2];
            v6 = v48;
            if v10 <= v48 {
              v6 = v10;
            }
            v29 = memcmp(v44,v35[1],v6 as u64);
            v30 = v48 as i64 - v10 as i64;
            if v29 != 0 {
              v30 = v29 as i64;
            }
            v1 = 0 < v30;
            if v30 <= -1 {
              v1 = 0xff;
            }
            v39 = (v39 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u64;
            v51 -= 0x18;
            v35 = v3;
            if !(v1 == 0x1) {
              break;
            }
          }
          v18 = v39;
          v3 = v82;
          if v1 == b'\0' {
            v28._8_8_ = v52 as u64;
            v28._0_8_ = 0xffffffffffffffff;
            v78 = v50;
            v79 = v39;
            v80 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
            if v47 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v47,1);
            }
            /* kuna: unstructured goto to label_104ab96a4 */ panic!("kuna: unstructured goto to label_104ab96a4");
          }
// label_104ab97c0:
          v82 = v18;
          if v50 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_104ab9808 */ panic!("kuna: unstructured goto to label_104ab9808");
          }
          v52 = v52[v82 as i64 + 0x115] as *mut *mut *mut *mut *mut *mut *mut u64;
          v50 = (v50 as i64 + -1) as *mut *mut *mut *mut *mut *mut u64;
          v82 = v3;
        }
      }
      v28._8_8_ = v44 as u64;
      v28._0_8_ = v47 as u64;
      v80 = core::ptr::null_mut__;
      v78 = v48;
      v79 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_104ab96a4 */ panic!("kuna: unstructured goto to label_104ab96a4");
    }
  }
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v23);
  __RNvCshTRkAf01xzq_14agent_profiles25validate_profile_settings(&mut v23,&mut v27);
  if v23 != 0xffffffffffffffff as *mut *mut *mut *mut u64 {
    v84._8_8_ = v26 as *mut *mut *mut u64;
    v84._0_8_ = v72 as *mut *mut *mut *mut *mut u64;
    v21 = v23 as *mut *mut *mut *mut *mut u64;
    v83 = v71 as *mut *const ();
    v85._8_8_ = v74 as u64;
    v85._0_8_ = v73 as u64;
    v86 = v75 as *mut *mut *mut u64;
    v32 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorE4fromCse8sEpx4w0MC_14delta_settings(&mut v21);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings8SettingsEBD_(v19);
    return v32;
  }
  memcpy(&mut v21,v19,0x290);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings8SettingsEBD_(a0);
  memcpy(a0,&mut v21,0x290);
  return 0;
// label_104ab9230:
  v85._8_8_ = 0;
  v85._0_8_ = v38 as u64;
  v83 = v31 as *mut *const ();
  v84._8_8_ = &mut v22;
  v21 = v42;
// label_104ab914c:
// label_104ab916c:
  v46 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10or_defaultCse8sEpx4w0MC_14delta_settings(&mut v21);
  v84._8_8_ = v48 as *mut *mut *mut u64;
  v84._0_8_ = v7 as *mut *mut *mut *mut *mut u64;
  v85._8_8_ = v36;
  v85._0_8_ = v52 as u64;
  v21 = v33 as *mut *mut *mut *mut *mut u64;
  v83 = v44 as *mut *const ();
  v24 = v51;
  v107 = v30;
  v108 = v37;
  __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsE6insertCse8sEpx4w0MC_14delta_settings(&mut v23,v46 + 0x90,&mut v24,&mut v21);
  if v23 != 0xffffffffffffffff as *mut *mut *mut *mut u64 {
    if v23 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v23,1);
    }
    if 1 <= (v26 as i64) {
      v52 = v73;
      v48 = v26;
// label_104ab8fac:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v48,1);
    }
  }
// label_104ab8fb4:
  v69 = v41;
  v40 = v41;
  if v41 == v45 {
    /* kuna: unstructured goto to label_104ab9254 */ panic!("kuna: unstructured goto to label_104ab9254");
  }
  /* kuna: unstructured goto to label_104ab8fc0 */ panic!("kuna: unstructured goto to label_104ab8fc0");
// label_104ab98d4:
  v85._8_8_ = 0;
  v85._0_8_ = v38 as u64;
  v21 = 0x6 as *mut *mut *mut *mut *mut u64;
  v83 = v31 as *mut *const ();
  v84._8_8_ = &mut v22;
  v84._0_8_ = 0x6 as *mut *mut *mut *mut *mut u64;
  v86 = v47;
  /* kuna: unstructured goto to label_104ab9390 */ panic!("kuna: unstructured goto to label_104ab9390");
// label_104ab9624:
  v81 = 0;
  v28._8_8_ = v44 as u64;
  v28._0_8_ = v47 as u64;
  v78 = v48;
  v79 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
  v80 = v52;
// label_104ab94c0:
  __RNvMs2_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE9or_insertCse8sEpx4w0MC_14delta_settings(v28,&mut v21);
  /* kuna: unstructured goto to label_104ab94cc */ panic!("kuna: unstructured goto to label_104ab94cc");
// label_104ab9808:
  v81 = 0;
  v28._8_8_ = v44 as u64;
  v28._0_8_ = v47 as u64;
  v78 = v48;
  v79 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
  v80 = v52;
// label_104ab96a4:
  __RNvMs2_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE9or_insertCse8sEpx4w0MC_14delta_settings(v28,&mut v21);
  /* kuna: unstructured goto to label_104ab96b0 */ panic!("kuna: unstructured goto to label_104ab96b0");
}
