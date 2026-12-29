// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::CompactNowUnavailableReason>::message
// Address: 0x10261ca50; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsc_Cs8IpwkmZUuEM_11thread_viewNtB5_27CompactNowUnavailableReason7message(mut a0: u64, mut a1: i64, mut a2: u64) // return-dupe
{
  let mut v1: u64; // stack - 0x50 | x2
  let mut v2: i64; // stack - 0x48 | x1
  let mut v3: *mut u8; // sp | stack - 0x30 | x8
  let mut v4: u64; // stack - 0x40 | x19
  let mut v5: u64; // stack - 0x38 | x1
  let mut v6: *mut *const (); // stack - 0x28
  
  if a1 <= 3 {
    if 1 < a1 {
      if a1 != 2 {
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x107e45209,0x34); // tail-call
        return;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x107e451dc,0x2d); // tail-call
      return;
    }
    if a1 != 0 {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x107e451bb,0x21); // tail-call
      return;
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x107e45181,0x3a); // tail-call
    return;
  }
  if a1 <= 5 {
    if a1 != 4 {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x107e45264,0x39); // tail-call
      return;
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x107e4523d,0x27); // tail-call
    return;
  }
  if a1 == 6 {
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x107e4529d,0x2b); // tail-call
    return;
  }
  if a1 == 7 {
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x107e452c8,0x33); // tail-call
    return;
  }
  v3 = &mut v1;
  v6 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v1 = a2;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v2,0x109397946,&mut v3);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,v4,v5);
  if v2 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v2,1);
  return;
}
