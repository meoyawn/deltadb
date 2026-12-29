// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::pin_ref
// Address: 0x102f2f2a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount7pin_ref(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) // return-dupe
{
  let mut v1: i64; // stack - 0x90 | x1
  let mut v2: *mut u8; // sp | stack - 0x60 | x8
  let mut v3: i64; // stack - 0x78 | x1
  let mut v4: *mut i64; // stack - 0x50 | x22
  let mut v5: *mut u64; // x23
  let mut v6: u64; // stack - 0x88
  let mut v7: u64; // stack - 0x70
  let mut v8: *mut *const (); // stack - 0x58 | x21
  let mut v9: *mut i64; // stack - 0x50 | x22 | x8
  let mut v10: *mut *const (); // stack - 0x48
  
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapNtNtCsbDOmPPY3Dh7_4path8rel_path17RelPathComponentsNvCs22YO9kUvf1T_14worktree_mount20escape_ref_componentEE9from_iterB3w_(&mut v2);
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs22YO9kUvf1T_14worktree_mount(&mut v3,v8,v9,0x107e6a6f2,1);
  if v9 != core::ptr::null_mut__ {
    v5 = (v8 as i64 + 8) as *mut u64;
    v4 = v9;
    loop {
      if v5[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v5,v5[-1],1);
      }
      v5 = &mut v5[3];
      v4 = (v4 as i64 + -1) as i64;
      if !(v4 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v2 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2 as i64 * 0x18,8);
  }
  v2 = 0x10967f868 as *mut i64;
  v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
  v9 = &mut v3;
  v10 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v1,0x1093a2ea1,&mut v2);
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
  }
  v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v10 = __RNvXsq_NtCs3D23YHuNlAj_7deltadb3gitNtB5_9CommitOidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v2 = &mut v1;
  v9 = a3 as *mut i64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x109358348,&mut v2);
  if v1 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v1,1);
  return;
}
