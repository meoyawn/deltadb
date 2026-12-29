// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::settings_tool::redact_value
// Address: 0x101230ba8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app13settings_tool12redact_value(unsigned long *a0) // return-dupe x3
{
  unsigned long v1; // x0 | x20
  char *v2; // x0 | x20
  unsigned long v3; // x0 | x20 | x8 | x9
  long v4; // x19
  long v5; // x20
  
  v3 = *a0 ^ 0x8000000000000000;
  if (0 <= (long)*a0)
    v3 = 5;
  if (v3 == 4) {
    if (!a0[3])
      return;
    v4 = a0[3] * 0x48;
    v3 = a0[2];
    do {
      v1 = v3 + 0x48;
      __RNvNtCs8hsSsqM5tuH_9delta_app13settings_tool12redact_value(v3);
      v4 -= 0x48;
      v3 = v1;
    } while (v4);
    return;
  }
  if (v3 != 5) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1);
    if (!v2)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v2[8] = 'D';
    v2[9] = ']';
    *(unsigned long *)v2 = *(unsigned long *)&s_107bd5451[0x194];
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(a0);
    *a0 = dat_107bc1a10;
    a0[1] = dat_107bc1a18;
    a0[2] = (unsigned long)v2;
    a0[3] = 10;
    return;
  }
  if (!a0[2])
    return;
  v5 = a0[2] * 0x68;
  v4 = a0[1] + 0x18;
  do {
    __RNvNtCs8hsSsqM5tuH_9delta_app13settings_tool12redact_value(v4);
    v4 += 0x68;
    v5 -= 0x68;
  } while (v5);
  return;
}
