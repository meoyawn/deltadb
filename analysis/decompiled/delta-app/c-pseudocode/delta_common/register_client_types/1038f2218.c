// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::register_client_types
// Address: 0x1038f2218; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs5yj3heXl1W2_12delta_common21register_client_types(unsigned long a0) // return-dupe
{
  long v1; // stack - 0x38 | x8
  long *v2; // x8
  long v3; // x9
  unsigned long *v4; // x19
  long v5; // stack - 0x28 | x20
  long v6; // stack - 0x30 | x8
  long v7; // stack - 0x28 | x20
  
  __RINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtB6_12TypeRegistry8registerNtCsd3o7nXBhynO_6thread10ThreadDataECs5yj3heXl1W2_12delta_common(a0,0x108291087,6);
  __RINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtB6_12TypeRegistry8registerNtNtCsd3o7nXBhynO_6thread15message_segment20UnavailableToolStateECs5yj3heXl1W2_12delta_common(a0,0x10829108d,0x16);
  __RINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtB6_12TypeRegistry8registerNtNtCsd3o7nXBhynO_6thread15message_segment16RuntimeToolStateECs5yj3heXl1W2_12delta_common(a0,0x1082910a3,0x12);
  __RINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtB6_12TypeRegistry8registerNtNtCsd3o7nXBhynO_6thread15message_segment12McpToolStateECs5yj3heXl1W2_12delta_common(a0,0x1082910b5,0xe);
  __RNvMs_NtCs8Xwf1g8Uyxg_8tools_ui12presentationNtB4_24ToolPresentationRegistry8built_in(&v1);
  __RNvMs_NtCs8Xwf1g8Uyxg_8tools_ui12presentationNtB4_24ToolPresentationRegistry14register_types(&v1,a0);
  if (v7) {
    v4 = (unsigned long *)(v6 + 0x18);
    v5 = v7;
    do {
      v2 = (long *)*v4;
      if ((v2) && (v3 = *v2, *v2 = v3 + -1, !(v3 + -1)))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCs8Xwf1g8Uyxg_8tools_ui14tool_formatter20FileNavigationTargetQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB2z_3app3AppEEp6OutputuEL_E9drop_slowB1s_(v4);
      v4 = &v4[5];
      v5 -= 1;
    } while (v5);
  }
  if (!v1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v1 * 0x28,8);
  return;
}
