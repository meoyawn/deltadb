// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::model_registry::opencode_go_api_key_error_report
// Address: 0x103a9edec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common14model_registry32opencode_go_api_key_error_report(struct_16 *a0,struct_53 *a1,unsigned long a2)
{
  unsigned char v1; // w9
  char v2 [296]; // stack - 0x150
  long v3; // x10 | x9
  long *v4; // x10
  char v5; // stack - 0x28
  
  if (a1->field_0x0 == 4) {
    v1 = a1->field_0x50;
    v3 = v1 - 0x17UL;
    if (v1 <= 0x17)
      v3 = 0;
    if (v3) { // branch-flip
      if (v3 != 1) { // branch-flip
        v3 = a1->field_0x60;
        v4 = &a1->field_0x58[2];
      }
      else {
        v4 = a1->field_0x58;
        v3 = a1->field_0x60;
      }
      if (v3 != 0xb) goto label_103a9ee7c;
    }
    else {
      v4 = (char *)a1->field_0x51;
      if (v1 != 0xb) goto label_103a9ee7c;
    }
    if (*v4 == 0x65646f436e65704f && *(long *)((long)v4 + 3) == 0x6f472065646f436e) {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(v2,"This OpenCode account does not have a Go subscription.",0x36,a2);
      v5 = 0;
      memcpy(a0,v2,0x130);
      return;
    }
  }
label_103a9ee7c:
  a0->field_0x0 = 2;
  a0->field_0x8 = 0;
  return;
}
