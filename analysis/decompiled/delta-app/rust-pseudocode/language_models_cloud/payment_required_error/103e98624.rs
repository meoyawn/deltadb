// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: language_models_cloud::payment_required_error
// Address: 0x103e98624; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud22payment_required_error(mut a0: *mut struct_83, mut a1: u16)
{
  let mut v1: u64; // q0 | ram 0x1097813e8
  let mut v2: *mut u8; // x0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,1) as *mut u8;
  if v2 != core::ptr::null_mut__ {
    *(&mut v2[0x20] as *mut u64) = s_1082c3220._105_8_;
    *(&mut v2[0x28] as *mut u64) = s_1082c3220._113_8_;
    *(&mut v2[0x30] as *mut u64) = s_1082c3220._121_8_;
    *(&mut v2[0x38] as *mut u64) = s_1082c3220._129_8_;
    *(&mut v2[0x40] as *mut u64) = s_1082c3220._137_8_;
    *(v2 as *mut u64) = s_1082c3220._73_8_;
    *(&mut v2[8] as *mut u64) = s_1082c3220._81_8_;
    *(&mut v2[0x10] as *mut u64) = s_1082c3220._89_8_;
    *(&mut v2[0x18] as *mut u64) = s_1082c3220._97_8_;
    v1 = dat_1097813e8;
    (*a0).field_0x50 = dat_1097813e0;
    (*a0).field_0x58 = v1;
    (*a0).field_0x60 = dat_1097813f0;
    (*a0).field_0x68 = a1;
    (*a0).field_0x10 = 0x48;
    (*a0).field_0x18 = v2;
    (*a0).field_0x20 = dat_1082c31f0;
    (*a0).field_0x28 = dat_1082c31f8;
    (*a0).field_0x48 = 0xffffffff;
    (*a0).field_0x0 = 7;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x48); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
