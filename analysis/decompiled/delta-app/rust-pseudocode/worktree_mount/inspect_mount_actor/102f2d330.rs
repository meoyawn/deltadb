// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::inspect_mount_actor
// Address: 0x102f2d330; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount19inspect_mount_actor(mut a0: *mut [u8; 16], mut a1: *mut struct_135) // return-dupe
{
  let mut v1: *mut i64; // stack - 0x78 | x19 | x21
  let mut v2: [u8; 16]; // q0 | stack - 0x60 | stack - 0x68
  let mut v3: *mut u64; // stack - 0x80 | x19 | x8
  let mut v4: u64; // stack - 0x68
  let mut v5: *mut u64; // stack - 0x50 | x8
  let mut v6: *mut i64; // stack - 0x78 | x19 | x21 | x8
  let mut v7: u8; // stack - 0x31
  let mut v8: i64; // tmp_ldxn | x10 | x8 | x9
  let mut v9: u64; // tmp_ldxn | x12 | x8 | x9
  let mut v10: *mut u64; // stack - 0x80 | x0 | x19
  let mut v11: u64; // stack - 0x70 | x10 | x9
  let mut v12: u64; // stack - 0x60
  let mut v13: u64; // stack - 0x58 | x8
  let mut v14: u64; // stack - 0x48
  let mut v15: u64; // stack - 0x40
  
  if a1 == core::ptr::null_mut__ {
// label_102f2d3b8:
    *(*a0 as *mut u64) = 0x8000000000000000;
    return;
  }
  if (*a1).field_0x0 & 1 == 0 {
    *(*a0 as *mut u64) = 0x8000000000000001;
    return;
  }
  v10 = (*a1).field_0x10;
  if (v10 == 0xffffffffffffffff as *mut u64 || (v9 = *v10, v9 == 0)) {
    /* kuna: unstructured goto to label_102f2d3b8 */ panic!("kuna: unstructured goto to label_102f2d3b8");
  }
  *v10 = v9 + 1;
  if 0xffffffffffffffff <= v9 {
    (*(SoftwareBreakpoint(1,0x102f2d548) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v3 = v10;
  if __RNvMsk_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeMount10is_stopped(&mut v10[2]) & 1 != 0 { // branch-flip
    *(*a0 as *mut u64) = 0x8000000000000006;
    v9 = *v10 - 1;
    *v10 = v9;
  }
  else {
    v8 = *(v10[0x1a] as *mut i64);
    *(v10[0x1a] as *mut i64) = v8 + 1;
    if v8 < 0 {
      (*(SoftwareBreakpoint(1,0x102f2d548) as *mut *const ()))();
      return;
    }
    v1 = v10[0x1a] as *mut i64;
    v11 = v10[0x1b];
    v9 = v1[2];
    v6 = v1;
    if 0xfffffffffffffff0 <= v9 || v9 & 8 != 0 { // branch-flip
// label_102f2d420:
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut v1[2],0);
    }
    else {
      if v1[2] != v9 {
        /* kuna: unstructured goto to label_102f2d420 */ panic!("kuna: unstructured goto to label_102f2d420");
      }
      v1[2] = v9 + 0x10;
    }
    v9 = v1[3];
    v11 = v1[0x10];
    v8 = v9 - 0x10;
    if v9 <= 0xf {
      v8 = 3;
    }
    if 2 <= v8 { // branch-flip
      if v8 != 2 { // branch-flip
        v4 = 0;
        v12 = 1;
        v15 = 0x60000020;
        v5 = &mut v4;
        v13 = 0;
        v14 = 0x10967fd68;
        if __RNvXs2a_NtCs3D23YHuNlAj_7deltadb8worktreeNtB6_10MountErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v1[3],&mut v5) != 0 {
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorMountNamespacedirectory_nameAbsPathBufMountRecordKey_,0x37,&mut v7,0x10967f9d0,0x10967fd98); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v2._8_8_ = v12;
        v2._0_8_ = v4;
        *a0 = v2._0_16_;
        *(a0[1] as *mut u64) = v13;
      }
      else {
        *(*a0 as *mut u64) = 0x8000000000000004;
      }
    }
    else if v8 != 0 { // branch-flip
      *(*a0 as *mut u64) = 0x8000000000000003;
    }
    else {
      *(*a0 as *mut u64) = 0x8000000000000002;
    }
    v10 = &mut v1[2] as *mut u64;
    v9 = *v10;
    *v10 = v9 - 0x10;
    LORelease();
    if v9 & 0xfffffffffffffff2 != 0x12 { // branch-flip
      v8 = *v6;
      *v6 = v8 + -1;
      LORelease();
    }
    else {
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v10);
      v8 = *v6;
      *v6 = v8 + -1;
      LORelease();
    }
    if v8 != 1 {
      v9 = *v3;
      *v3 = v9 - 1;
      if v9 - 1 != 0 {
        return;
      }
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountE9drop_slowBH_(&mut v3); // return-dupe
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StateNtNtCs3D23YHuNlAj_7deltadb8worktree11MountStatusEEE9drop_slowB2K_(&mut v6);
    v9 = *v3 - 1;
    *v3 = v9;
  }
  if v9 != 0 {
    return;
  }
  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountE9drop_slowBH_(&mut v3);
  return;
}
