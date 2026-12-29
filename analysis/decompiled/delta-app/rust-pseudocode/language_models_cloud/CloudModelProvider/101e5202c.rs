// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <language_models_cloud::CloudModelProvider<delta_app::cloud_session::LlmTokenProvider>>::config
// Address: 0x101e5202c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE6configB19_(mut a0: *mut struct_16, mut a1: *mut u64, mut a2: i64, mut a3: *mut ())
{
  let mut v1: *mut (); // x22
  let mut v2: u64; // x23
  let mut v3: u8; // w22
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: u64; // x8
  let mut v6: *mut u64; // x1 | x21 | x23 | x26
  let mut v7: *mut i64; // x25
  let mut v8: *mut u64; // x21 | x23 | x26
  
  if a2 != 0 {
    a2 <<= 3;
    v3 = *((a3 as i64 + 0x38) as *mut u8);
    v4 = v3 as u64 - 0x17;
    if v3 <= 0x17 {
      v4 = 0;
    }
    if v4 != 0 { // branch-flip
      v1 = *((a3 as i64 + 0x40) as *mut *mut ());
      v2 = *((a3 as i64 + 0x48) as *mut u64);
      v6 = a1;
      if v4 != 1 { // branch-flip
        loop {
          v8 = &mut v6[1];
          v7 = *v6 as *mut i64;
          if (v7[0xe] == v2 && (v4 = v7[0xd], memcmp((v4 + 0x10) as *mut (),(v1 as i64 + 0x10) as *mut (),v2) == 0)) {
// label_101e5212c:
            v4 = *v7;
            *v7 = v4 + 1;
            if v4 <= -1 {
              (*(SoftwareBreakpoint(1,0x101e52180) as *mut *const ()))(); // jump-as-call
              return;
            }
            v5 = *a1;
            (*a0).field_0x0 = 0xffffffffffffffff;
            (*a0).field_0x8 = v5;
            return;
          }
          a2 -= 8;
          a1 = v8;
          v6 = v8;
          if !(a2 != 0) {
            break;
          }
        }
      }
      else {
        loop {
          v8 = &mut v6[1];
          v7 = *v6 as *mut i64;
          if (v7[0xe] == v2 && (v4 = v7[0xd], memcmp((v4 + 0x10) as *mut (),v1,v2) == 0)) {
            /* kuna: unstructured goto to label_101e5212c */ panic!("kuna: unstructured goto to label_101e5212c");
          }
          a2 -= 8;
          a1 = v8;
          v6 = v8;
          if !(a2 != 0) {
            break;
          }
        }
      }
    }
    else {
      v6 = a1;
      loop {
        v8 = &mut v6[1];
        v7 = *v6 as *mut i64;
        if (v7[0xe] == v3 as u64 && (v4 = v7[0xd], memcmp((v4 + 0x10) as *mut (),(a3 as i64 + 0x39) as *mut (),v3 as u64) == 0)) {
          /* kuna: unstructured goto to label_101e5212c */ panic!("kuna: unstructured goto to label_101e5212c");
        }
        a2 -= 8;
        a1 = v8;
        v6 = v8;
        if !(a2 != 0) {
          break;
        }
      }
    }
  }
  __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a3); // tail-call
  return;
}
