// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::ImageSource>::load
// Address: 0x10522a3e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_Csd3o7nXBhynO_6threadNtB4_11ImageSource4load(mut a0: *mut struct_93, mut a1: u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x40
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut struct_95; // x0
  let mut v4: *mut struct_94; // x0
  let mut v5: *mut i64; // x19
  let mut v6: u64; // x20
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: u32; // stack - 0x30 | w9
  
  if (*a0).field_0x0 != 0x1 { // branch-flip
    v1._0_16_ = *((*a0).field_0x1 as *mut [u8; 16]);
    v8 = *((&mut (*a0).field_0x10 as i64 + 1) as *mut u32);
    v7 = __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext9load_blob(a1,v1);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut struct_94;
    if v4 != core::ptr::null_mut__ {
      (*v4).field_0x0 = SUB168(v7,0);
      (*v4).field_0x8 = SUB168(v7,8);
      (*v4).field_0x20 = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  }
  else {
    v5 = (*a0).field_0x8;
    v2 = *v5;
    *v5 = v2 + 1;
    if v2 < 0 {
      (*(SoftwareBreakpoint(1,0x10522a4c0) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v6 = (*a0).field_0x10;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut struct_95;
    if v3 != core::ptr::null_mut__ {
      (*v3).field_0x0 = v5;
      (*v3).field_0x8 = v6;
      (*v3).field_0x10 = 0;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  (*(SoftwareBreakpoint(1,0x10522a4c0) as *mut *const ()))();
  return;
}
