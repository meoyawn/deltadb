// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::comment_reply::CommentReplyBlock>::reply_text
// Address: 0x1053bc75c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCsd3o7nXBhynO_6thread13comment_replyNtB2_17CommentReplyBlock10reply_text(mut a0: *mut u64, mut a1: *mut (), mut a2: u64) // return-dupe x2
{
  let mut v1: i64; // stack - 0x58 | x1
  let mut v2: *mut (); // x0 | x23
  let mut v3: *mut (); // x0 | x22
  let mut v4: i64; // x1 | x21
  let mut v5: u64; // x24
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: u64; // stack - 0x50 | x20
  let mut v8: u64; // stack - 0x48 | x1
  
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(&mut v1,a2,*((a1 as i64 + 0x38) as *mut u64),*((a1 as i64 + 0x40) as *mut u64));
  v6 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsd3o7nXBhynO_6thread(v7,v8);
  v4 = SUB168(v6,8);
  v2 = SUB168(v6,0);
  if 0 <= v4 {
    /* kuna: unstructured goto to label_1053bc7b0 */ panic!("kuna: unstructured goto to label_1053bc7b0");
  }
  v5 = 0;
  loop {
    v2 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v5,v4) as *mut ();
// label_1053bc7b0:
    if v4 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = 1;
    v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,1) as *mut ();
    if v3 != core::ptr::null_mut__ {
      memcpy(v3,v2,v4);
      *a0 = v4;
      a0[1] = v3 as u64;
      a0[2] = v4;
      if v1 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1); // return-dupe
      return;
    }
  }
  *a0 = 0;
  a0[1] = 1;
  a0[2] = 0;
  if v1 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
  return;
}
