// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::seed_prompt
// Address: 0x1019262b8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless11seed_prompt(mut a0: u64, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 403]; // stack - 0x1f0 | w8
  let mut v2: [u8; 21]; // stack - 0x5d
  let mut v3: [u64; 3]; // stack - 0x48
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(v2);
  v3[0] = 0xffffffffffffffff;
  __RINvMsF_Csd3o7nXBhynO_6threadNtB6_6Thread26insert_trailing_draft_textINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECsltTK35yF6pL_14delta_headless(v1,a0,v2,v3,a1,a2);
  if v1[0] != 0xff {
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107dbb142,0x37,0x1095c8e28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
