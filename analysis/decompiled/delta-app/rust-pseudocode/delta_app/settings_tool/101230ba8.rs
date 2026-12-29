// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::settings_tool::redact_value
// Address: 0x101230ba8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app13settings_tool12redact_value(mut a0: *mut u64) // return-dupe x3
{
  let mut v1: u64; // x0 | x20
  let mut v2: *mut u8; // x0 | x20
  let mut v3: u64; // x0 | x20 | x8 | x9
  let mut v4: i64; // x19
  let mut v5: i64; // x20
  
  v3 = *a0 ^ 0x8000000000000000;
  if 0 <= (*a0 as i64) {
    v3 = 5;
  }
  if v3 == 4 {
    if a0[3] == 0 {
      return;
    }
    v4 = a0[3] * 0x48;
    v3 = a0[2];
    loop {
      v1 = v3 + 0x48;
      __RNvNtCs8hsSsqM5tuH_9delta_app13settings_tool12redact_value(v3);
      v4 -= 0x48;
      v3 = v1;
      if !(v4 != 0) {
        break;
      }
    }
    return;
  }
  if v3 != 5 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut u8;
    if v2 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v2[8] = b'D';
    v2[9] = b']';
    *(v2 as *mut u64) = s_107bd5451._404_8_;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(a0);
    *a0 = dat_107bc1a10;
    a0[1] = dat_107bc1a18;
    a0[2] = v2 as u64;
    a0[3] = 10;
    return;
  }
  if a0[2] == 0 {
    return;
  }
  v5 = a0[2] * 0x68;
  v4 = a0[1] + 0x18;
  loop {
    __RNvNtCs8hsSsqM5tuH_9delta_app13settings_tool12redact_value(v4);
    v4 += 0x68;
    v5 -= 0x68;
    if !(v5 != 0) {
      break;
    }
  }
  return;
}
