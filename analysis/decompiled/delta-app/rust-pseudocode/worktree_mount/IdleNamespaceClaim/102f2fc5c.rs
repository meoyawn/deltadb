// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::IdleNamespaceClaim>::archive
// Address: 0x102f2fc5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs9_Cs22YO9kUvf1T_14worktree_mountNtB5_18IdleNamespaceClaim7archive(mut a0: *mut struct_133, mut a1: *mut ())
{
  let mut v1: [u8; 328]; // stack - 0x198
  let mut v2: [u8; 16]; // stack - 0xc70
  let mut v3: *mut i64; // stack - 0xc98 | x23
  let mut v4: [u8; 2752]; // stack - 0xc60
  let mut v5: *mut i64; // stack - 0xc88 | x8
  let mut v6: i64; // tmp_ldxn | x8 | x9
  let mut v7: *mut [u8; 16]; // x0 | x20
  let mut v8: *mut i64; // stack - 0xc98 | x23
  let mut v9: [u8; 16]; // d0 | q0
  let mut v10: u64; // stack - 0xc80 | x9
  let mut v11: u16; // stack - 0xc78 | w8
  let mut v12: *mut [u8; 16]; // stack - 0x1a0 | x0 | x20
  let mut v13: u8; // stack - 0x50
  let mut v14: [u8; 8]; // q0 | stack - 0xc90
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut [u8; 16];
  if v7 != core::ptr::null_mut__ { // branch-flip
    v9._8_8_ = 1;
    v9._0_8_ = 1;
    *v7 = v9._0_16_;
    *(v7[1] as *mut u64) = 0;
    v7[2][0] = 0;
    *(&mut v7[2][8] as *mut u64) = 0;
    v7[3][8] = 0;
    *(v7[4] as *mut u64) = 0;
    v7[5][0] = 0;
    v7[5][8] = 0;
    v6 = *(*v7 as *mut i64);
    *(*v7 as *mut i64) = v6 + 1;
    if 0 <= v6 {
      v11 = *((a1 as i64 + 0x40) as *mut u16);
      v8 = *((a1 as i64 + 0x20) as *mut *mut i64);
      v6 = *v8;
      *v8 = v6 + 1;
      if 0 <= v6 {
        v14._0_16_ = *((a1 as i64 + 0x28) as *mut [u8; 16]);
        v6 = **((a1 as i64 + 0x30) as *mut *mut i64);
        **((a1 as i64 + 0x30) as *mut *mut i64) = v6 + 1;
        if 0 <= v6 {
          v10 = *((a1 as i64 + 0x38) as *mut u64);
          v3 = v8;
          memcpy(v1,a1,0x148);
          v12 = v7;
          v13 = 0;
          __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMs9_Cs22YO9kUvf1T_14worktree_mountNtB1a_18IdleNamespaceClaim7archive0EB1a_(v2,&mut v3,v4,0x10967fa08);
          __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs22YO9kUvf1T_14worktree_mount(v2);
          (*a0).field_0x0 = v7;
          (*a0).field_0x10 = 0;
          v6 = *v8;
          *v8 = v6 + -1;
          LORelease();
          if v6 != 1 { // branch-flip
            v6 = *v5;
            *v5 = v6 + -1;
            LORelease();
          }
          else {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v3);
            v6 = *v5;
            *v5 = v6 + -1;
            LORelease();
          }
          if v6 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v5);
          return;
        }
      }
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
  }
  (*(SoftwareBreakpoint(1,0x102f2fdd4) as *mut *const ()))(); // jump-as-call
  return;
}
