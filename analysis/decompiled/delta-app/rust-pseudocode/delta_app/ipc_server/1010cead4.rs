// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::ipc_server::watch_output::overflow
// Address: 0x1010cead4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCs8hsSsqM5tuH_9delta_app10ipc_server12watch_output8overflow(mut a0: *mut u64, mut a1: *mut (), mut a2: u64)
{
  let mut v1: *mut (); // x0 | x20
  let mut v2: *mut u64; // x8
  let mut v3: u64; // x22
  
  if 0 <= (a2 as i64) {
    /* kuna: unstructured goto to label_1010ceb00 */ panic!("kuna: unstructured goto to label_1010ceb00");
  }
  v3 = 0;
  loop {
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2) as *mut ();
    a0 = v2;
// label_1010ceb00:
    if a2 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = 1;
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
    if v1 != core::ptr::null_mut__ {
      memcpy(v1,a1,a2);
// label_1010ceb40:
      *(&mut a0[4] as *mut u8) = 0xc;
      a0[2] = v1 as u64;
      a0[3] = a2;
      *a0 = 0x800000000000000b;
      a0[1] = a2;
      return;
    }
  }
  v1 = 0x1 as *mut ();
  /* kuna: unstructured goto to label_1010ceb40 */ panic!("kuna: unstructured goto to label_1010ceb40");
}
