// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::model_usage::opencode_prices::vendor_identity
// Address: 0x100f21760; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices15vendor_identity(mut a0: *mut u64, mut a1: *mut i64, mut a2: i64, mut a3: *mut (), mut a4: u64)
{
  let mut v1: bool; // tmp
  let mut v2: *mut i64; // x1 | x9
  let mut v3: *mut u8; // x8
  let mut v4: u64; // x9
  let mut v5: i64; // x9
  let mut v6: u64; // x19
  let mut v7: u64; // x20
  
  if a2 != 0xb { // branch-flip
    if (a2 != 8 || (*a1 != 0x65646f636e65706f)) {
      /* kuna: unstructured goto to label_100f21828 */ panic!("kuna: unstructured goto to label_100f21828");
    }
    v3 = _zen_Uuidcopy_;
    v7 = 4;
    v6 = a4 - 4;
    if a4 <= 3 {
      /* kuna: unstructured goto to label_100f21828 */ panic!("kuna: unstructured goto to label_100f21828");
    }
  }
  else {
    if *a1 != 0x65646f636e65706f || *((a1 as i64 + 3) as *mut i64) != 0x6f672d65646f636e {
      /* kuna: unstructured goto to label_100f21828 */ panic!("kuna: unstructured goto to label_100f21828");
    }
    v3 = _go__;
    v7 = 3;
    v6 = a4 - 3;
    if a4 <= 2 {
      /* kuna: unstructured goto to label_100f21828 */ panic!("kuna: unstructured goto to label_100f21828");
    }
  }
  if memcmp(v3,a3,v7) != 0 {
// label_100f21828:
    *a0 = 0;
    return;
  }
  v2 = (a3 as i64 + v7) as *mut i64;
  if 5 <= v6 { // branch-flip
    if *((a3 as i64 + (a4 - 5)) as *mut i32) == 0x6572662d && *((a3 as i64 + (a4 - 1)) as *mut u8) == b'e' {
      /* kuna: unstructured goto to label_100f21828 */ panic!("kuna: unstructured goto to label_100f21828");
    }
    if v6 <= 6 {
      if *(v2 as *mut i32) != 0x2d747067 {
// label_100f21910:
        if *(v2 as *mut i32) != 0x6b6f7267 || *((v2 as i64 + 4) as *mut u8) != b'-' {
          __RNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage13vendor_prices15vendor_identity(a0,v2,v6); // tail-call, return-dupe
          return;
        }
        v3 = _x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_;
        v4 = 4;
        /* kuna: unstructured goto to label_100f21974 */ panic!("kuna: unstructured goto to label_100f21974");
      }
      /* kuna: unstructured goto to label_100f21948 */ panic!("kuna: unstructured goto to label_100f21948");
    }
    if *(v2 as *mut i32) == 0x75616c63 && *((v2 as i64 + 3) as *mut i32) == 0x2d656475 {
      v3 = _anthropicopencode_;
      v4 = 9;
      /* kuna: unstructured goto to label_100f21974 */ panic!("kuna: unstructured goto to label_100f21974");
    }
    if *(v2 as *mut i32) == 0x2d747067 {
      /* kuna: unstructured goto to label_100f21948 */ panic!("kuna: unstructured goto to label_100f21948");
    }
    if *(v2 as *mut i32) != 0x696d6567 || *((v2 as i64 + 3) as *mut i32) != 0x2d696e69 {
      /* kuna: unstructured goto to label_100f21910 */ panic!("kuna: unstructured goto to label_100f21910");
    }
    if v6 == 0xe {
      if *v2 == 0x332d696e696d6567 && *((v2 as i64 + 6) as *mut i64) == 0x6f72702d312e332d {
        v3 = 0x107bb6742 as *mut u8;
        v4 = 6;
        v6 = 0x16;
        v2 = 0x107bb726b as *mut i64;
        /* kuna: unstructured goto to label_100f21974 */ panic!("kuna: unstructured goto to label_100f21974");
      }
      v5 = *v2;
      v1 = *((v2 as i64 + 6) as *mut i64) == 0x6873616c662d332d;
      if v5 == 0x332d696e696d6567 && v1 {
        v2 = 0x107bb728f as *mut i64;
      }
      v6 = 0xe;
      if v5 == 0x332d696e696d6567 && v1 {
        v6 = 0x16;
      }
    }
    v3 = 0x107bb6742 as *mut u8;
  }
  else {
    if (v6 != 4 || (*(v2 as *mut i32) != 0x2d747067)) {
      __RNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage13vendor_prices15vendor_identity(a0,v2,v6);
      return;
    }
// label_100f21948:
    v3 = 0x107814a0d as *mut u8;
  }
  v4 = 6;
// label_100f21974:
  *a0 = v3 as u64;
  a0[1] = v4;
  a0[2] = v2 as u64;
  a0[3] = v6;
  return;
}
