// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::validate_custom_providers
// Address: 0x104a5e94c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings25validate_custom_providers(mut a0: *mut (), mut a1: i64) -> *mut *const ()
{
  let mut v1: *mut (); // x20
  let mut v2: *mut *mut *mut u64; // stack - 0x38 | x8
  let mut v3: *mut *mut *mut u64; // stack - 0x38 | stack - 0x50 | x1 | x8
  let mut v4: [u64; 2]; // stack - 0x68
  let mut v5: *mut *const (); // stack - 0x30 | x0 | x19
  let mut v6: u64; // stack - 0x58
  let mut v7: *mut *const (); // stack - 0x30 | stack - 0x48 | x0 | x8
  let mut v8: u64; // stack - 0x28 | stack - 0x40 | x9
  let mut v9: *mut *const (); // stack - 0x30 | x0
  let mut v10: u64; // stack - 0x28 | x9
  
  v4[0] = 0;
  v6 = 0;
  if a1 != 0 {
    v1 = (a0 as i64 + a1 * 0x80) as *mut ();
    loop {
      v5 = __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings8validate(a0) as *mut *const ();
      if v5 != core::ptr::null_mut__ {
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4); // return-dupe
        return v5;
      }
      __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(&mut v2,*((a0 as i64 + 0x20) as *mut u64),*((a0 as i64 + 0x28) as *mut u64));
      v5 = v9;
      if v2 == 0xffffffffffffffff as *mut *mut *mut u64 {
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4);
        return v5;
      }
      v3 = v2;
      v7 = v9;
      v8 = v10;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v2,&mut v3);
      if __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtB7_7set_val9SetValZSTE6insertCse8sEpx4w0MC_14delta_settings(v4,&mut v2) != 0 {
        v2 = &mut v3 as *mut *mut *mut u64;
        v9 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093edd30,&mut v2) as *mut *const ();
        if v3 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
        }
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4);
        return v5;
      }
      if v3 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
      }
      a0 = (a0 as i64 + 0x80) as *mut ();
      if !(a0 != v1) {
        break;
      }
    }
  }
  v5 = core::ptr::null_mut__;
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4);
  return v5;
}
