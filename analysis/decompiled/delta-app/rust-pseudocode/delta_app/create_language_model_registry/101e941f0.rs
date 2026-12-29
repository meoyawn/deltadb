// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::create_language_model_registry
// Address: 0x101e941f0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsf6Ugp14WWaS_9delta_app30create_language_model_registry(mut a0: *mut struct_24, mut a1: *mut u32, mut a2: *mut ()) // return-dupe x2
{
  let mut v1: i64; // x10
  let mut v2: *mut u32; // x9
  let mut v3: i64; // x10 | x12 | x9
  let mut v4: bool; // tmp
  let mut v5: u32; // w10
  let mut v6: [u8; 16]; // q0 | q3 | ram 0x107de0750 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x4e0 | stack - 0xf0 | x1:x0
  let mut v7: [u8; 16]; // q1 | stack - 0x18c | stack - 0x190
  let mut v8: [u8; 16]; // q0 | stack - 0x180
  let mut v9: struct_16; // q1 | stack - 0xc8 | stack - 0xd0
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x480 | stack - 0x86 | stack - 0x87 | stack - 0x88
  let mut v11: *mut *const (); // stack - 0x188 | stack - 0x80
  let mut v12: [u8; 8]; // stack - 0x4c0
  let mut v13: u32; // stack - 0x420
  let mut v14: [u8; 16]; // q0 | stack - 0x4a0
  let mut v15: u32; // stack - 0x100 | stack - 0x190 | stack - 0x420 | stack - 0x90 | w25 | w26
  let mut v16: u32; // stack - 0x190 | stack - 0x90 | w26
  let mut v17: *mut (); // d1 | stack - 0x148 | stack - 0x170 | stack - 0x190 | x1 | x19 | x23 | x8
  let mut v18: *mut *const (); // stack - 0x188 | stack - 0x418 | stack - 0x440 | stack - 0x80 | x9
  let mut v19: [u8; 16]; // d0 | q0 | ram 0x1095fa8b0 | stack - 0xe0 | x8
  let mut v20: [u8; 32]; // q1 | q2 | stack - 0x120 | stack - 0x3f0 | stack - 0x400
  let mut v21: u32; // stack - 0x1b0 | w22
  let mut v22: [u8; 16]; // q1 | stack - 0xb0
  let mut v23: u32; // stack - 0x100 | stack - 0x190 | w25
  let mut v24: i64; // tmp_ldxn | x12 | x8 | x9
  let mut v25: *mut (); // x0 | x21
  let mut v26: *mut struct_16; // x0
  let mut v27: *mut [u8; 16]; // x0
  let mut v28: u64; // x1
  let mut v29: u64; // x1
  let mut v30: u64; // x1
  let mut v31: u64; // x1
  let mut v32: u64; // x1
  let mut v33: *mut i64; // x0 | x25 | x8
  let mut v34: i64; // d0 | stack - 0x178 | stack - 0x180 | stack - 0x408 | stack - 0x78 | stack - 0x88 | stack - 0xd0 | stack - 0xf8 | tmp_ldxn | x0 | x12 | x23 | x24 | x26 | x8 | x9
  let mut v35: *mut u32; // x21 | x8 | x9
  let mut v36: u64; // x24 | x8
  let mut v37: *mut u32; // x0 | x22
  let mut v38: u64; // x1 | x23
  let mut v39: *mut u64; // x1 | x20 | x21 | x23 | x26 | x8 | x9
  let mut v40: *mut (); // stack - 0x148 | stack - 0x190 | x23
  let mut v41: u64; // x24
  let mut v42: u64; // x24 | x8
  let mut v43: *mut i64; // x0 | x25 | x8
  let mut v44: u32; // stack - 0x190 | stack - 0x90 | w10 | w26
  let mut v45: *mut u32; // x0 | x22 | x27 | x9
  let mut v46: *mut u32; // x28
  let mut v47: i64; // xzr
  let mut v48: [u8; 16]; // q0 | q1 | q3 | ram 0x107de0740 | ram 0x107de0770 | stack - 0x188 | stack - 0x1a0 | stack - 0x4d0 | stack - 0x80
  let mut v49: i64; // stack - 0x4b8 | x0
  let mut v50: [u8; 16]; // q1 | stack - 0x490
  let mut v51: i64; // stack - 0x470 | stack - 0x78 | x8 | x9
  let mut v52: [u8; 16]; // q0 | stack - 0x190 | stack - 0x460 | stack - 0x4a0
  let mut v53: [u8; 16]; // q1 | stack - 0x180 | stack - 0x450 | stack - 0x490
  let mut v54: *mut *const (); // stack - 0x440
  let mut v55: i64; // q0 | stack - 0x438 | stack - 0x478
  let mut v56: i64; // stack - 0x430 | stack - 0x470 | x8 | x9
  let mut v57: u32; // stack - 0x41c
  let mut v58: *mut *const (); // stack - 0x418 | x9
  let mut v59: i64; // stack - 0x410
  let mut v60: i64; // d0 | stack - 0x408
  let mut v61: u64; // d0 | stack - 0x170 | stack - 0x400
  let mut v62: u64; // q0 | stack - 0x168 | stack - 0x3f8
  let mut v63: u64; // d1 | stack - 0x160 | stack - 0x3f0
  let mut v64: i64; // q1 | stack - 0x158 | stack - 0x3e8 | x0
  let mut v65: i64; // stack - 0x3e0 | x1 | x8
  let mut v66: u32; // stack - 0x1ac | w21
  let mut v67: i64; // stack - 0x1a8 | x8
  let mut v68: u64; // stack - 0x1a0
  let mut v69: u64; // stack - 0x198 | x8
  let mut v70: u32; // stack - 0x18c | stack - 0x41c | stack - 0x8c | stack - 0xfc | w24 | w25
  let mut v71: i64; // stack - 0x180 | stack - 0x410 | stack - 0x438 | stack - 0x78 | x0
  let mut v72: *mut *const (); // d0 | stack - 0x178 | stack - 0x80 | x8
  let mut v73: [u8; 16]; // d0 | q0 | q1 | stack - 0x140 | stack - 0x168 | stack - 0x170 | stack - 0x3f8 | stack - 0x400 | stack - 0xb0
  let mut v74: [u8; 16]; // d1 | q1 | q2 | stack - 0x130 | stack - 0x158 | stack - 0x160 | stack - 0x3e8 | stack - 0x3f0 | stack - 0xa0
  let mut v75: i64; // stack - 0x150 | stack - 0x3e0 | x8
  let mut v76: u64; // q1 | stack - 0x140 | stack - 0x168
  let mut v77: *mut *const (); // stack - 0x138 | stack - 0x418 | x0
  let mut v78: i64; // stack - 0x130 | stack - 0x410
  let mut v79: i64; // stack - 0x128 | stack - 0x408
  let mut v80: u32; // stack - 0x18c | stack - 0xfc | w24
  let mut v81: i64; // stack - 0xf8 | x8
  let mut v82: u64; // stack - 0xf0
  let mut v83: *mut *const (); // stack - 0xe8 | x8
  let mut v84: i64; // ram 0x1095fa8c0 | stack - 0xd0 | x24 | x8
  let mut v85: u64; // stack - 0xc8
  let mut v86: struct_16; // q0 | stack - 0xc0
  let mut v87: [u8; 16]; // q2 | stack - 0xa0
  let mut v88: u32; // stack - 0x18c | stack - 0x8c | w25
  let mut v89: u8; // stack - 0x88 | w0
  let mut v90: u8; // stack - 0x87
  let mut v91: [u8; 6]; // stack - 0x86
  let mut v92: *mut *const (); // stack - 0x188 | stack - 0x80 | stack - 0xe8 | x8
  let mut v93: i64; // stack - 0x180 | stack - 0x78 | x8
  
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,a1);
  v40 = (*a1 as u64) as *mut ();
  v42 = a1[1] as u64;
  v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 as i64 + 0x28,v40,v42);
  if SUB168(v6._0_16_,0) == 0 {
// label_101e94dc4:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_app::cloud_session::CloudSessiondelta_app::model_providers::open_ai_subscribed::OpenAiSubscribedModelProviderdelta_app::model_providers::grok::GrokModelProviderdelta_app::model_providers::grok::auth::State_,0x26,s_1095fa3b8);
    (*(SoftwareBreakpoint(1,0x101e94dec) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v45 = 0x22a9e62a4aef519b as *mut u32;
  (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13);
  if v58 != 0x22a9e62a4aef519b as *mut *const () || CONCAT44(v57,v13) != 0x24dcddb6fbfbadb6 {
    /* kuna: unstructured goto to label_101e94dc4 */ panic!("kuna: unstructured goto to label_101e94dc4");
  }
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v14,SUB168(v6._0_16_,0) + 0x220);
  *((a2 as i64 + 0x568) as *mut i64) = *((a2 as i64 + 0x568) as *mut i64) + 1;
  v37 = *((a2 as i64 + 0x48) as *mut *mut u32);
  v35 = &mut v37[4];
  if *(v35 as *mut i64) != 0 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(&mut v37[4],v28,0xffffffff);
    v43 = *(&mut v37[10] as *mut *mut i64);
    v33 = (v37[0xc] as u64) as *mut i64;
    if v43 <= v33 {
// label_101e9430c:
      if (0xfffffffe as *mut i64) < v43 {
        /* kuna: unstructured goto to label_101e94da0 */ panic!("kuna: unstructured goto to label_101e94da0");
      }
      if v43 == *(&mut v37[6] as *mut *mut i64) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&mut v37[6]);
      }
      v39 = (*(&mut v37[8] as *mut i64) + v43 as i64 * 0x10) as *mut u64;
      v44 = 1;
      *v39 = 1;
      *(&mut v39[1] as *mut u32) = 1;
      *(&mut v37[10] as *mut i64) = v43 as i64 + 1;
      v37[0xc] = v43 as i32 + 1;
      /* kuna: unstructured goto to label_101e94350 */ panic!("kuna: unstructured goto to label_101e94350");
    }
  }
  else {
    v35[0] = 8;
    v35[1] = 0;
    v43 = *(&mut v37[10] as *mut *mut i64);
    v33 = (v37[0xc] as u64) as *mut i64;
    if v43 <= v33 {
      /* kuna: unstructured goto to label_101e9430c */ panic!("kuna: unstructured goto to label_101e9430c");
    }
  }
  v45 = (*(&mut v37[8] as *mut i64) + v33 as i64 * 0x10) as *mut u32;
  v44 = v45[2] | 1;
  v37[0xc] = *v45;
  v45[0] = 1;
  v45[1] = 0;
  v45[2] = v44;
  v43 = v33;
// label_101e94350:
  v37[0xd] = v37[0xd] + 1;
  v45 = &mut v37[4];
  if *(v45 as *mut i64) == 8 {
    *(v45 as *mut i64) = v47;
    /* kuna: unstructured goto to label_101e94370 */ panic!("kuna: unstructured goto to label_101e94370");
  }
// label_101e945f8:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v45,0);
// label_101e94370:
  v46 = &mut v15;
  v34 = *((a2 as i64 + 0x48) as *mut i64);
  loop {
    v24 = *((v34 + 8) as *mut i64);
    while v24 != -1 {
      if v24 < 0 {
        /* kuna: unstructured goto to label_101e94920 */ panic!("kuna: unstructured goto to label_101e94920");
      }
      v1 = v24 + 1;
      v3 = *((v34 + 8) as *mut i64);
      v4 = v3 == v24;
      v24 = v3;
      if v4 {
        *((v34 + 8) as *mut i64) = v1;
        v37 = &mut v16;
        v91 = ((v34 as u64) >> 0x10) as [u8; 6];
        v90 = ((v34 as u64) >> 8) as u8;
        v89 = v34 as u8;
        v48._0_16_ = dat_107de0740;
        v93 = SUB168(dat_107de0740,8);
        v34 = v93;
        v92 = SUB168(dat_107de0740,0);
        v11 = v92;
        v16 = v44;
        v88 = v43 as i32;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v17,&mut v16);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v18,&mut v16);
        v70 = ((a2 as u64) >> 0x20) as u32;
        v15 = a2 as u32;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,a1);
        v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 as i64 + 0x28,v40,v42);
        a1 = SUB168(v6._0_16_,0);
        if a1 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101e94dc4 */ panic!("kuna: unstructured goto to label_101e94dc4");
        }
        (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13);
        if v58 != 0x22a9e62a4aef519b as *mut *const () || CONCAT44(v57,v13) != 0x24dcddb6fbfbadb6 {
          /* kuna: unstructured goto to label_101e94dc4 */ panic!("kuna: unstructured goto to label_101e94dc4");
        }
        v24 = **(&mut a1[0x80] as *mut *mut i64);
        **(&mut a1[0x80] as *mut *mut i64) = v24 + 1;
        if v24 < 0 {
          (*(SoftwareBreakpoint(1,0x101e94dec) as *mut *const ()))();
          return;
        }
        __RNvMs_NtNtCsf6Ugp14WWaS_9delta_app15model_providers18open_ai_subscribedNtB4_29OpenAiSubscribedModelProvider3new(&mut v13,v19,*(&mut a1[0x80] as *mut u64),*(&mut a1[0x82] as *mut u64),&mut v15);
        if v71 != -1 {
          v24 = *((v71 + 8) as *mut i64);
          *((v71 + 8) as *mut i64) = v24 + -1;
          LORelease();
          if v24 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,0x50,8);
          }
        }
        if *((a2 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
          v72 = *((*((a2 as i64 + 0x140) as *mut i64) + *((a2 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut *mut *const ());
        }
        else {
          v72 = core::ptr::null_mut__;
        }
        v74._8_8_ = v78;
        v74._0_8_ = v77 as u64;
        v73._8_8_ = v76;
        v73._0_8_ = v17 as u64;
        v15 = 5;
        v18 = v11;
        v71 = v34;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a2,&mut v15);
        v10[1] = v90;
        v10[0] = v89;
        v10._2_6_ = v91;
        v10._8_8_ = v92 as u64;
        v51 = v93;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsf6Ugp14WWaS_9delta_app(a2 as i64 + 0x58,v44,v43);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x270,0x10) as *mut ();
        if v25 == core::ptr::null_mut__ {
          v45 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x270) as *mut u32;
          /* kuna: unstructured goto to label_101e945f8 */ panic!("kuna: unstructured goto to label_101e945f8");
        }
        memcpy(v25,&mut v13,0x270);
        v6._0_16_ = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsf6Ugp14WWaS_9delta_app(a2 as i64 + 0x28,v44,v43,v25,0x1095fa490);
        v39 = SUB168(v6._0_16_,8);
        v45 = SUB168(v6._0_16_,0);
        if v45 != core::ptr::null_mut__ {
          if *v39 as *mut *const () != core::ptr::null_mut__ {
            (*(*v39 as *mut *const ()))();
            v37 = v45;
          }
          if v39[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v39[1],v39[2]);
          }
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a2);
        v53._0_16_ = v50._0_16_;
        v54 = v10._0_8_ as *mut *const ();
        v55 = v10._8_8_;
        v56 = v51;
        v52._0_16_ = v14._0_16_;
        *((a2 as i64 + 0x568) as *mut i64) = *((a2 as i64 + 0x568) as *mut i64) + 1;
        v45 = *((a2 as i64 + 0x48) as *mut *mut u32);
        v35 = &mut v45[4];
        if *(v35 as *mut i64) != 0 { // branch-flip
          __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(&mut v45[4],v29,0xffffffff);
          a1 = *(&mut v45[10] as *mut *mut u32);
          v35 = (v45[0xc] as u64) as *mut u32;
          if a1 <= v35 {
            /* kuna: unstructured goto to label_101e94620 */ panic!("kuna: unstructured goto to label_101e94620");
          }
// label_101e945c0:
          v2 = (*(&mut v45[8] as *mut i64) + v35 as i64 * 0x10) as *mut u32;
          v5 = v2[2];
          v37 = ((v5 | 1) as u64) as *mut u32;
          v45[0xc] = *v2;
          v2[0] = 1;
          v2[1] = 0;
          v2[2] = v5 | 1;
          a1 = v35;
        }
        else {
          v35[0] = 8;
          v35[1] = 0;
          a1 = *(&mut v45[10] as *mut *mut u32);
          v35 = (v45[0xc] as u64) as *mut u32;
          if v35 < a1 {
            /* kuna: unstructured goto to label_101e945c0 */ panic!("kuna: unstructured goto to label_101e945c0");
          }
// label_101e94620:
          if (0xfffffffe as *mut u32) < a1 {
            /* kuna: unstructured goto to label_101e94da0 */ panic!("kuna: unstructured goto to label_101e94da0");
          }
          if a1 == *(&mut v45[6] as *mut *mut u32) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&mut v45[6]);
          }
          v39 = (*(&mut v45[8] as *mut i64) + a1 as i64 * 0x10) as *mut u64;
          v37 = 0x1 as *mut u32;
          *v39 = 1;
          *(&mut v39[1] as *mut u32) = 1;
          *(&mut v45[10] as *mut i64) = a1 as i64 + 1;
          v45[0xc] = a1 as i32 + 1;
        }
        v45[0xd] = v45[0xd] + 1;
        v45 = &mut v45[4];
        if *(v45 as *mut i64) == 8 {
          *(v45 as *mut i64) = v47;
          /* kuna: unstructured goto to label_101e94684 */ panic!("kuna: unstructured goto to label_101e94684");
        }
        /* kuna: unstructured goto to label_101e9494c */ panic!("kuna: unstructured goto to label_101e9494c");
      }
    }
    InstructionSynchronizationBarrier();
  }
// label_101e9494c:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v45,0);
// label_101e94684:
  v67 = *((a2 as i64 + 0x48) as *mut i64);
  v45 = &mut v13;
// label_101e94694:
  v34 = *((v67 + 8) as *mut i64);
  loop {
    if v34 == -1 {
      /* kuna: unstructured goto to label_101e94690 */ panic!("kuna: unstructured goto to label_101e94690");
    }
    if v34 < 0 {
      /* kuna: unstructured goto to label_101e94920 */ panic!("kuna: unstructured goto to label_101e94920");
    }
    v3 = v34 + 1;
    v24 = *((v67 + 8) as *mut i64);
    v4 = v24 != v34;
    v34 = v24;
    if !(v4) {
      break;
    }
  }
  *((v67 + 8) as *mut i64) = v3;
  v21 = SUB84(v37,0);
  v66 = SUB84(a1,0);
  v48._0_16_ = dat_107de0770;
  v69 = SUB168(dat_107de0770,8);
  v68 = SUB168(dat_107de0770,0);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,&mut v21);
  v71 = v55;
  v18 = v54;
  v72 = v56 as *mut *const ();
  v15 = v44;
  v70 = v43 as i32;
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v13,&mut v21);
  v76 = CONCAT44(v57,v13);
  v77 = v58;
  v79 = v60;
  v78 = v59;
  v17 = a2;
  v43 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v43[2] as *mut u8) != 0x1 { // branch-flip
    v6._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v65 = SUB168(v6._0_16_,8);
    v64 = SUB168(v6._0_16_,0);
    v43[1] = v65;
    *(&mut v43[2] as *mut u8) = 1;
  }
  else {
    v64 = *v43;
    v65 = v43[1];
  }
  *v43 = v64 + 1;
  v57 = 0;
  v13 = 0;
  v58 = 0x8 as *mut *const ();
  v61 = SUB168(dat_1095fa540,8);
  v60 = SUB168(dat_1095fa540,0);
  v63 = SUB168(dat_1095fa550,8);
  v62 = SUB168(dat_1095fa550,0);
  v59 = 0;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,v12);
  __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtNtCsf6Ugp14WWaS_9delta_app15model_providers19ModelProviderHandleNtNtB1G_13cloud_session12CloudSessionEEB1G_(&mut v13,v19,&mut v17);
  __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtNtCsf6Ugp14WWaS_9delta_app15model_providers19ModelProviderHandleNtNtB1E_18open_ai_subscribed29OpenAiSubscribedModelProviderEEB1G_(&mut v13,&mut v15,&mut v17);
  v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v17 as i64 + 0x28,v40,v42);
  v34 = SUB168(v6._0_16_,0);
  if v34 == 0 {
    /* kuna: unstructured goto to label_101e94dc4 */ panic!("kuna: unstructured goto to label_101e94dc4");
  }
  (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v15);
  if v18 != 0x22a9e62a4aef519b as *mut *const () || CONCAT44(v70,v15) != 0x24dcddb6fbfbadb6 {
    /* kuna: unstructured goto to label_101e94dc4 */ panic!("kuna: unstructured goto to label_101e94dc4");
  }
  v24 = **((v34 + 0x200) as *mut *mut i64);
  **((v34 + 0x200) as *mut *mut i64) = v24 + 1;
  if v24 < 0 {
    (*(SoftwareBreakpoint(1,0x101e94dec) as *mut *const ()))();
    return;
  }
  v41 = *((v34 + 0x200) as *mut u64);
  v38 = *((v34 + 0x208) as *mut u64);
  v18 = SUB168(v52._0_16_,8);
  v70 = SUB164(v52._0_16_,4);
  v15 = SUB164(v52._0_16_,0);
  v72 = SUB168(v53._0_16_,8);
  v71 = SUB168(v53._0_16_,0);
  __RNvNtCs5yj3heXl1W2_12delta_common13feature_flags6global(v17);
  v89 = __RNvMNtCs5yj3heXl1W2_12delta_common13feature_flagsNtB2_12FeatureFlags17baseten_available();
  v88 = 0;
  v16 = 0;
  v90 = 0;
  __RNvNtCshdRJxU4jLHg_21delta_model_providers12registration27register_settings_providers(v19,&mut v13,v41,v38,&mut v15,&mut v16,&mut v17);
  v38 = v30;
  if v84 != 0 {
    v39 = (v19._8_8_ + 8) as *mut u64;
    v43 = 0xffffffffffffffff as *mut i64;
    v34 = v84;
    loop {
      if 0x19 <= *(&mut v39[-1] as *mut u8) {
        v24 = *(*v39 as *mut i64);
        *(*v39 as *mut i64) = v24 + -1;
        LORelease();
        if v24 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v39);
          v38 = v31;
        }
      }
      v39 = &mut v39[3];
      v34 -= 1;
      if !(v34 != 0) {
        break;
      }
    }
  }
  if v19._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19._8_8_,v19._0_8_ * 0x18,8);
    v38 = v32;
  }
  v40 = v17;
  *((v17 as i64 + 0x568) as *mut i64) = *((v17 as i64 + 0x568) as *mut i64) + 1;
  v34 = *((v17 as i64 + 0x48) as *mut i64);
  if *((v34 + 0x10) as *mut i64) != 0 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(v34 + 0x10,v38,0xffffffff);
    v42 = *((v34 + 0x28) as *mut u64);
    v36 = *((v34 + 0x30) as *mut u32) as u64;
    if v42 <= v36 {
      /* kuna: unstructured goto to label_101e94988 */ panic!("kuna: unstructured goto to label_101e94988");
    }
// label_101e948f4:
    v39 = (*((v34 + 0x20) as *mut i64) + v36 * 0x10) as *mut u64;
    v44 = *(&mut v39[1] as *mut u32);
    v43 = ((v44 | 1) as u64) as *mut i64;
    *((v34 + 0x30) as *mut u32) = *(v39 as *mut u32);
    *v39 = 1;
    *(&mut v39[1] as *mut u32) = v44 | 1;
    v42 = v36;
  }
  else {
    *((v34 + 0x10) as *mut i64) = 8;
    v42 = *((v34 + 0x28) as *mut u64);
    v36 = *((v34 + 0x30) as *mut u32) as u64;
    if v36 < v42 {
      /* kuna: unstructured goto to label_101e948f4 */ panic!("kuna: unstructured goto to label_101e948f4");
    }
// label_101e94988:
    if 0xfffffffe < v42 {
      /* kuna: unstructured goto to label_101e94da0 */ panic!("kuna: unstructured goto to label_101e94da0");
    }
    if v42 == *((v34 + 0x18) as *mut u64) {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(v34 + 0x18);
    }
    v39 = (*((v34 + 0x20) as *mut i64) + v42 * 0x10) as *mut u64;
    v43 = 0x1 as *mut i64;
    *v39 = 1;
    *(&mut v39[1] as *mut u32) = 1;
    *((v34 + 0x28) as *mut u64) = v42 + 1;
    *((v34 + 0x30) as *mut i32) = v42 as i32 + 1;
  }
  *((v34 + 0x34) as *mut i32) = *((v34 + 0x34) as *mut i32) + 1;
  v33 = (v34 + 0x10) as *mut i64;
  if *v33 == 8 {
    *v33 = v47;
    /* kuna: unstructured goto to label_101e949ec */ panic!("kuna: unstructured goto to label_101e949ec");
  }
// label_101e94db8:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v33,0);
// label_101e949ec:
  v6._0_16_ = dat_107de0750;
  v34 = *((v40 as i64 + 0x48) as *mut i64);
  loop {
    v24 = *((v34 + 8) as *mut i64);
// label_101e949fc:
    if v24 != -1 {
      if 0 <= v24 {
        /* kuna: unstructured goto to label_101e94a08 */ panic!("kuna: unstructured goto to label_101e94a08");
      }
      v70 = 1;
      v15 = 0x95faac0;
      v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10938b026,&mut v15,0x1095faad0);
// label_101e94d88:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
      /* kuna: unstructured goto to label_101e94d94 */ panic!("kuna: unstructured goto to label_101e94d94");
    }
    InstructionSynchronizationBarrier();
  }
// label_101e94690:
  InstructionSynchronizationBarrier();
  /* kuna: unstructured goto to label_101e94694 */ panic!("kuna: unstructured goto to label_101e94694");
// label_101e94920:
  v57 = 1;
  v13 = 0x95faac0;
  v58 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
  v45 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10938b026,&mut v13,0x1095faad0) as *mut u32;
  /* kuna: unstructured goto to label_101e9494c */ panic!("kuna: unstructured goto to label_101e9494c");
// label_101e94a08:
  v1 = v24 + 1;
  v3 = *((v34 + 8) as *mut i64);
  v4 = v3 != v24;
  v24 = v3;
  if v4 {
    /* kuna: unstructured goto to label_101e949fc */ panic!("kuna: unstructured goto to label_101e949fc");
  }
  *((v34 + 8) as *mut i64) = v1;
  v83 = SUB168(dat_107de0750,8);
  v82 = SUB168(dat_107de0750,0);
  v23 = v43 as u32;
  v80 = v42 as i32;
  v81 = v34;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v22,&mut v23);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v18,&mut v23);
  v70 = ((v40 as u64) >> 0x20) as u32;
  v15 = v40 as u32;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,v12);
  __RNvMs_NtNtCsf6Ugp14WWaS_9delta_app15model_providers4grokNtB4_17GrokModelProvider3new(v19,&mut v16,&mut v15);
  if v71 != -1 {
    v34 = *((v71 + 8) as *mut i64);
    *((v71 + 8) as *mut i64) = v34 + -1;
    LORelease();
    if v34 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,0x50,8);
    }
  }
  if *((v40 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
    v34 = *((*((v40 as i64 + 0x140) as *mut i64) + *((v40 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut i64);
  }
  else {
    v34 = 0;
  }
  v73._0_16_ = v22._0_16_;
  v74._0_16_ = v87._0_16_;
  *(&mut v46[2] as *mut [u8; 16]) = v6._0_16_;
  v15 = 5;
  v72 = v34 as *mut *const ();
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v40,&mut v15);
  v91 = ((v82 as u64) >> 0x10) as [u8; 6];
  v90 = ((v82 as u64) >> 8) as u8;
  v89 = v82 as u8;
  v88 = ((v81 as u64) >> 0x20) as u32;
  v16 = v81 as u32;
  v92 = v83;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsf6Ugp14WWaS_9delta_app(v40 as i64 + 0x58,v43,v42);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut struct_16;
  if v26 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101e94d88 */ panic!("kuna: unstructured goto to label_101e94d88");
  }
  v9.field_0x8 = v85;
  v9.field_0x0 = v84;
  (*v26).field_0x0 = v19._0_8_;
  (*v26).field_0x8 = v19._8_8_;
  v26[1] = v9;
  v26[2] = v86;
  v6._0_16_ = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsf6Ugp14WWaS_9delta_app(v40 as i64 + 0x28,v43,v42,v26,0x1095fa4b0);
  v39 = SUB168(v6._0_16_,8);
  if SUB168(v6._0_16_,0) != 0 {
    if *v39 as *mut *const () != core::ptr::null_mut__ {
      (*(*v39 as *mut *const ()))();
      v45 = &mut v13;
    }
    if v39[1] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v6._0_16_,0),v39[1],v39[2]);
    }
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v40);
  *(&mut v46[2] as *mut u64) = CONCAT44(v88,v16);
  *(&mut v46[4] as *mut u64) = CONCAT62(v91,CONCAT11(v90,v89));
  v72 = v92;
  v19._0_16_ = dat_1095fa8b0;
  v84 = dat_1095fa8c0;
  v15 = v43 as u32;
  v70 = v42 as i32;
  __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry23register_provider_afterINtNtCsf6Ugp14WWaS_9delta_app15model_providers19ModelProviderHandleNtNtB1K_4grok17GrokModelProviderEEB1M_(&mut v13,&mut v15,v19,&mut v17);
  v73._8_8_ = v62;
  v73._0_8_ = v61;
  v74._8_8_ = v64;
  v74._0_8_ = v63;
  v75 = v65;
  v18 = v58;
  v70 = v57;
  v15 = v13;
  v72 = v60 as *mut *const ();
  v71 = v59;
  if v77 != 0xffffffffffffffff as *mut *const () {
    v34 = *(&mut v77[8] as *mut i64);
    *(&mut v77[8] as *mut i64) = v34 + -1;
    LORelease();
    if v34 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,0x50,8);
    }
  }
  if *((a2 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
    v34 = *((*((a2 as i64 + 0x140) as *mut i64) + *((a2 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut i64);
  }
  else {
    v34 = 0;
  }
  v62 = SUB168(v20._0_16_,8);
  v61 = v20._0_16_ as u64;
  v64 = SUB168(v20._16_16_,8);
  v63 = v20._16_16_ as u64;
  *(&mut v45[2] as *mut [u8; 16]) = v48._0_16_;
  v13 = 5;
  v60 = v34;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a2,&mut v13);
  v6._8_8_ = v68;
  v6._0_8_ = v67;
  *&mut (*a0).field_0x8 = v6._0_16_;
  (*a0).field_0x18 = v69;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsf6Ugp14WWaS_9delta_app(a2 as i64 + 0x58,v37,a1);
  (*a0).field_0x0 = v37 as i32;
  (*a0).field_0x4 = a1 as i32;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
  if v27 != core::ptr::null_mut__ {
    *(v27[2] as *mut u64) = v73._0_8_;
    *(&mut v27[2][8] as *mut u64) = v73._8_8_;
    *(v27[3] as *mut u64) = v74._0_8_;
    *(&mut v27[3][8] as *mut u64) = v74._8_8_;
    *(v27[4] as *mut i64) = v75;
    v7._4_4_ = v70;
    v7._0_4_ = v15;
    v7._8_8_ = v18 as u64;
    v8._8_8_ = v72 as u64;
    v8._0_8_ = v71;
    *v27 = v7._0_16_;
    v27[1] = v8._0_16_;
    v6._0_16_ = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsf6Ugp14WWaS_9delta_app(a2 as i64 + 0x28,v37,a1,v27,0x1095fa410);
    v39 = SUB168(v6._0_16_,8);
    if SUB168(v6._0_16_,0) != 0 {
      if *v39 as *mut *const () != core::ptr::null_mut__ {
        (*(*v39 as *mut *const ()))();
      }
      if v39[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v6._0_16_,0),v39[1],v39[2]);
      }
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a2);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v12);
    if v49 == -1 {
      return;
    }
    v34 = *((v49 + 8) as *mut i64);
    *((v49 + 8) as *mut i64) = v34 + -1;
    LORelease();
    if v34 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,0x50,8);
    return;
  }
// label_101e94d94:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_101e94da0:
  v33 = __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(0x107dd692e,0xf,0x1095f07f0) as *mut i64;
  /* kuna: unstructured goto to label_101e94db8 */ panic!("kuna: unstructured goto to label_101e94db8");
}
