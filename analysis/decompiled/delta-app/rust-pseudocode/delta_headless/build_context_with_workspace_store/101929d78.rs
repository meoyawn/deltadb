// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::build_context_with_workspace_store
// Address: 0x101929d78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless34build_context_with_workspace_store(mut a0: *mut struct_61, mut a1: *mut (), mut a2: *mut (), mut a3: u64, mut a4: *mut i64, mut a5: u64, mut a6: *mut u64, mut a7: *mut i64, mut a8: u64, mut a9: *mut [u8; 16], mut a10: u8, mut a11: *mut ())
{
  let mut v1: i64; // x10
  let mut v2: i64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: *mut u64; // stack - 0x7e0 | x15
  let mut v5: *mut u64; // stack - 0x7d8 | x14
  let mut v6: u16; // stack - 0x7f8 | w9
  let mut v7: *mut [u8; 16]; // stack + 0x8 | x24
  let mut v8: u8; // stack + 0x10 | stack - 0x864 | w13 | w8
  let mut v9: i64; // stack - 0x7b0 | x8
  let mut v10: u32; // stack - 0x820
  let mut v11: u64; // d1 | stack - 0xb0
  let mut v12: u32; // stack - 0x7d0 | w25
  let mut v13: *mut i64; // q0 | stack - 0x7c0 | stack - 0x818 | x10
  let mut v14: [u8; 16]; // q0 | stack - 0x90
  let mut v15: i64; // stack - 0x7c8 | tmp_ldxn | x0 | x11 | x24 | x8 | x9
  let mut v16: *mut u64; // x0 | x1 | x20 | x27 | x8 | x9
  let mut v17: *mut (); // x0 | x20
  let mut v18: *mut i64; // x1
  let mut v19: *mut i64; // stack - 0x7c0 | stack - 0x818 | stack - 0x820 | x0 | x1 | x21 | x8
  let mut v20: u64; // x22 | x8
  let mut v21: i64; // stack - 0x7b8 | stack - 0x810 | x12 | x9
  let mut v22: *mut i64; // stack - 0x818 | stack - 0x848 | x1 | x10 | x21 | x4
  let mut v23: *mut u64; // stack - 0x7f0 | x11
  let mut v24: u64; // stack + 0x0 | stack - 0x800 | stack - 0x870 | x12 | x14 | x8
  let mut v25: u64; // x13 | x14 | x16 | x22 | x8
  let mut v26: *mut u64; // stack - 0x7e8 | x13
  let mut v27: *mut u64; // stack - 0x828 | x20 | x6
  let mut v28: *mut (); // stack + 0x18 | stack - 0x820 | stack - 0x830 | x2 | x23
  let mut v29: u32; // stack - 0x7d0 | w25
  let mut v30: *mut u64; // x0 | x27
  let mut v31: *mut u64; // x0 | x28
  let mut v32: i64; // xzr
  let mut v33: [u8; 16]; // q0 | stack - 0x810 | x1:x0
  let mut v34: u64; // q0
  let mut v35: u64; // d1
  let mut v36: u64; // q1
  let mut v37: u64; // stack - 0x850 | x10 | x22 | x3
  let mut v38: *mut i64; // stack - 0x848 | x21 | x4 | x8
  let mut v39: *mut (); // stack - 0x830 | x2 | x23 | x8
  let mut v40: *mut u64; // stack - 0x828 | x20 | x6 | x9
  let mut v41: u32; // stack - 0x81c
  let mut v42: i64; // stack - 0x7b8 | stack - 0x810 | x0 | x8
  let mut v43: u64; // d0 | stack - 0x808
  let mut v44: u64; // d1 | stack - 0x800 | stack - 0xb0 | x12
  let mut v45: u64; // q1 | stack - 0x7f8 | stack - 0xa8
  let mut v46: [u8; 16]; // q2 | stack - 0x7f0 | stack - 0xa0
  let mut v47: *mut u64; // stack - 0x7e0 | x15
  let mut v48: *mut u64; // stack - 0x7d8 | x14
  let mut v49: u32; // stack - 0x7cc | w22
  let mut v50: i64; // stack - 0x7c8 | x8
  let mut v51: *mut i64; // stack - 0x7c0 | stack - 0x818
  let mut v52: i64; // stack - 0x7b8 | stack - 0x810 | x8
  let mut v53: *mut *const (); // stack - 0x7a8 | x9
  let mut v54: u64; // q1 | stack - 0xa8
  let mut v55: [u8; 16]; // q2 | stack - 0xa0
  let mut v56: [u8; 16]; // q1 | stack - 0x80
  
  v19 = *((a1 as i64 + 0x10) as *mut *mut i64);
  v15 = *v19;
  *v19 = v15 + 1;
  if v15 < 0 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v6 = *((a1 as i64 + 0x38) as *mut u16);
  v22 = *((a1 as i64 + 0x18) as *mut *mut i64);
  v15 = *v22;
  *v22 = v15 + 1;
  if v15 < 0 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v33 = *((a1 as i64 + 0x20) as *mut [u8; 16]);
  v15 = **((a1 as i64 + 0x28) as *mut *mut i64);
  **((a1 as i64 + 0x28) as *mut *mut i64) = v15 + 1;
  if v15 < 0 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v24 = *((a1 as i64 + 0x30) as *mut u64);
  v23 = *((a1 as i64 + 0x40) as *mut *mut u64);
  v25 = *v23;
  *v23 = v25 + 1;
  if 0xffffffffffffffff <= v25 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v26 = *((a1 as i64 + 0x48) as *mut *mut u64);
  v25 = *v26;
  *v26 = v25 + 1;
  if 0xffffffffffffffff <= v25 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v4 = *((a1 as i64 + 0x50) as *mut *mut u64);
  v5 = *((a1 as i64 + 0x58) as *mut *mut u64);
  v25 = *v4;
  *v4 = v25 + 1;
  if (0xffffffffffffffff <= v25 || (v25 = *v5, *v5 = v25 + 1, 0xffffffffffffffff <= v25)) {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v41 = ((v19 as u64) >> 0x20) as u32;
  v10 = SUB84(v19,0);
  v43 = SUB168(v33,8);
  v42 = SUB168(v33,0);
  v45 = CONCAT62(v45._2_6_,v6);
  v46._8_8_ = v26 as u64;
  v46._0_8_ = v23 as u64;
  v13 = v22;
  v44 = v24;
  v47 = v4;
  v48 = v5;
  __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore3new(&mut v9,&mut v10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x140,8) as *mut u64;
  if v16 != core::ptr::null_mut__ { // branch-flip
    *v16 = 1;
    v16[1] = 1;
    memcpy(&mut v16[2],&mut v9,0x130);
    v28 = a11;
    v15 = *a7;
    *a7 = v15 + 1;
    if v15 < 0 {
      (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
      return;
    }
    v33 = __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache3new(a7);
    v19 = SUB168(v33,8);
    v31 = SUB168(v33,0);
    *((v28 as i64 + 0x568) as *mut i64) = *((v28 as i64 + 0x568) as *mut i64) + 1;
    v27 = *((v28 as i64 + 0x48) as *mut *mut u64);
    v22 = v19;
    v30 = v16;
    v37 = a3;
    v38 = a4;
    v39 = a2;
    v40 = a6;
    if v27[2] != 0 {
      /* kuna: unstructured goto to label_101929f30 */ panic!("kuna: unstructured goto to label_101929f30");
    }
    v27[2] = 8;
    v25 = v27[5];
    v20 = *(&mut v27[6] as *mut u32) as u64;
    if v25 <= v20 {
      /* kuna: unstructured goto to label_101929f50 */ panic!("kuna: unstructured goto to label_101929f50");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x140);
    v19 = v18;
    v27 = a6;
    v22 = a4;
    v28 = a2;
// label_101929f30:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(&mut v27[2],v19,0xffffffff);
    v25 = v27[5];
    v20 = *(&mut v27[6] as *mut u32) as u64;
    if v25 <= v20 {
// label_101929f50:
      if 0xfffffffe < v25 {
        __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(_SlotMap_is_fullworktree_not_foundfile_backed_buffer_inode_must_have_a_file_pathdeltadb::client_,0xf,0x1095c9568);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x107dbb11d,0x1f,s_1095c8bb0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if v25 == v27[3] {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&mut v27[3]);
      }
      v16 = (v27[4] + v25 * 0x10) as *mut u64;
      v29 = 1;
      *v16 = 1;
      *(&mut v16[1] as *mut u32) = 1;
      v27[5] = v25 + 1;
      *(&mut v27[6] as *mut i32) = v25 as i32 + 1;
      /* kuna: unstructured goto to label_101929f94 */ panic!("kuna: unstructured goto to label_101929f94");
    }
  }
  v16 = (v27[4] + v20 * 0x10) as *mut u64;
  v29 = *(&mut v16[1] as *mut u32) | 1;
  *(&mut v27[6] as *mut u32) = *(v16 as *mut u32);
  *v16 = 1;
  *(&mut v16[1] as *mut u32) = v29;
  v25 = v20;
// label_101929f94:
  v7 = a9;
  *((v27 as i64 + 0x34) as *mut i32) = *((v27 as i64 + 0x34) as *mut i32) + 1;
  v19 = &mut v27[2];
  if *v19 == 8 {
    *v19 = v32;
    /* kuna: unstructured goto to label_101929fb8 */ panic!("kuna: unstructured goto to label_101929fb8");
  }
// label_10192a298:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v19,0);
// label_101929fb8:
  v8 = a10;
  v24 = a8;
  v15 = *((v28 as i64 + 0x48) as *mut i64);
  loop {
    v21 = *((v15 + 8) as *mut i64);
    while v21 != -1 {
      if v21 < 0 {
        v9 = 0x1095c9060;
        v53 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsltTK35yF6pL_14delta_headless;
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109379724,&mut v9,0x1095c9070);
        (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
        return;
      }
      v1 = v21 + 1;
      v2 = *((v15 + 8) as *mut i64);
      v3 = v2 == v21;
      v21 = v2;
      if v3 {
        *((v15 + 8) as *mut i64) = v1;
        v52 = SUB168(dat_10774e830,8);
        v21 = v52;
        v51 = SUB168(dat_10774e830,0);
        v19 = v51;
        v12 = v29;
        v49 = v25 as i32;
        v50 = v15;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v11,&mut v12);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v13,&mut v12);
        v41 = ((v28 as u64) >> 0x20) as u32;
        v10 = SUB84(v28,0);
        v14._0_16_ = *v7;
        v56._0_16_ = v7[1];
        v20 = *v31;
        *v31 = v20 + 1;
        if (0xffffffffffffffff <= v20 || ((v22 != core::ptr::null_mut__ && (v15 = *v22, *v22 = v15 + 1, v15 < 0)))) {
          (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
          return;
        }
        __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace3new(&mut v9,v14,v31,v22,&mut v10);
        if v42 != -1 {
          v15 = *((v42 + 8) as *mut i64);
          *((v42 + 8) as *mut i64) = v15 + -1;
          LORelease();
          if v15 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,0x50,8);
          }
        }
        if *((v28 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
          v43 = *((*((v28 as i64 + 0x140) as *mut i64) + *((v28 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
        }
        else {
          v43 = 0;
        }
        v44 = v11;
        v45 = v54;
        v46._0_16_ = v55._0_16_;
        v10 = 5;
        v13 = v19;
        v42 = v21;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v28,&mut v10);
        v13 = v51;
        v41 = ((v50 as u64) >> 0x20) as u32;
        v10 = v50 as u32;
        v42 = v52;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsltTK35yF6pL_14delta_headless(v28 as i64 + 0x58,v29,v25);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x700,0x10) as *mut ();
        if v17 == core::ptr::null_mut__ {
          v19 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x700) as *mut i64;
          /* kuna: unstructured goto to label_10192a298 */ panic!("kuna: unstructured goto to label_10192a298");
        }
        memcpy(v17,&mut v9,0x700);
        v33 = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsltTK35yF6pL_14delta_headless(v28 as i64 + 0x28,v29,v25,v17,0x1095c8c08);
        v16 = SUB168(v33,8);
        v15 = SUB168(v33,0);
        if v15 != 0 {
          if *v16 as *mut *const () != core::ptr::null_mut__ {
            (*(*v16 as *mut *const ()))(v15);
          }
          if v16[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v16[1],v16[2]);
          }
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v28);
        v33 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v28 as i64 + 0x28,v29,v25);
        if (SUB168(v33,0) != 0 && ((**((SUB168(v33,8) + 0x18) as *mut *mut *const ()))(&mut v9), v53 == 0xc9d60661509f9b0 as *mut *const () && v9 == -0x7d03343d044ebdfb)) {
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone((*a0).field_0x68,SUB168(v33,0) + 0x570);
          v34 = v40[1];
          v35 = v40[2];
          v36 = v40[3];
          (*a0).field_0x28 = *v40;
          (*a0).field_0x30 = v34;
          (*a0).field_0x0 = a1;
          (*a0).field_0x8 = v39;
          (*a0).field_0x10 = v37;
          (*a0).field_0x18 = v38;
          (*a0).field_0x20 = a5;
          (*a0).field_0x38 = v35;
          (*a0).field_0x40 = v36;
          (*a0).field_0x48 = a7;
          (*a0).field_0x50 = v31;
          (*a0).field_0x58 = v22;
          (*a0).field_0x60 = v24;
          (*a0).field_0x88 = v30;
          (*a0).field_0x90 = v29;
          (*a0).field_0x94 = v25 as i32;
          (*a0).field_0x98 = CONCAT44(v41,v10);
          (*a0).field_0xa0 = v13;
          (*a0).field_0xa8 = v42;
          (*a0).field_0xb0 = v8;
          return;
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x107dbb11d,0x1f,s_1095c8bb0);
      }
    }
    InstructionSynchronizationBarrier();
  }
}
