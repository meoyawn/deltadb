// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::partial_json::IncrementalJsonFixer>::push_str
// Address: 0x1030f07d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCsjRfj4QlNGuc_5tools12partial_jsonNtB2_20IncrementalJsonFixer8push_str(struct_128 *a0,unsigned char *a1,long a2) // return-dupe
{
  unsigned char *v1; // x20
  unsigned char v2; // w9
  unsigned int v3; // w10
  unsigned int v4; // w10 | w8
  long v5; // x22 | x8
  unsigned char *v6; // x1 | x9
  
  if (!a2)
    return;
  v1 = &a1[a2];
  while( true ) {
    v6 = &a1[1];
    v4 = *a1;
    if ('\0' <= (char)*a1) { // branch-flip
      v2 = a0->field_0x19;
      a1 = v6;
label_1030f0868:
      if (!(v2 & 1)) goto label_1030f0898;
label_1030f07fc:
      a0->field_0x19 = 0;
    }
    else {
      if (v4 <= 0xdf) {
        v6 = &a1[2];
        v4 = a1[1] & 0x3f | (v4 & 0x1f) << 6;
        v2 = a0->field_0x19;
        a1 = v6;
        goto label_1030f0868;
      }
      v3 = a1[2] & 0x3f | (a1[1] & 0x3f) << 6;
      if (0xf0 <= v4) {
        v6 = &a1[4];
        v4 = a1[3] & 0x3f | v3 << 6 | (v4 & 7) << 0x12;
        v2 = a0->field_0x19;
        a1 = v6;
        goto label_1030f0868;
      }
      a1 = &a1[3];
      v4 = v3 | (v4 & 0x1f) << 0xc;
      if (a0->field_0x19 & 1) goto label_1030f07fc;
label_1030f0898:
      v2 = a0->field_0x18;
      if ((v4 != 0x5c) || (!(v2 & 1))) {
        if (v4 != 0x22) { // branch-flip
          if (!(v2 & 1)) {
            if (0x7b <= v4) { // branch-flip
              if (v4 == 0x7b) {
                v5 = a0->field_0x10;
                if (v5 == a0->field_0x0)
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsjRfj4QlNGuc_5tools12partial_json9DelimiterE8grow_oneBQ_(a0);
                *(char *)(a0->field_0x8 + v5) = 0;
                goto label_1030f0990;
              }
              if (((v4 == 0x7d) && (v5 = a0->field_0x10, v5)) && (!(*(unsigned char *)(a0->field_0x8 + v5 + -1) & 1))) goto label_1030f0928;
            }
            else if (v4 != 0x5b) { // branch-flip
              if (((v4 == 0x5d) && (v5 = a0->field_0x10, v5)) && (*(char *)(a0->field_0x8 + v5 + -1) == '\x01')) {
label_1030f0928:
                a0->field_0x10 = v5 + -1;
              }
            }
            else {
              v5 = a0->field_0x10;
              if (v5 == a0->field_0x0)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsjRfj4QlNGuc_5tools12partial_json9DelimiterE8grow_oneBQ_(a0);
              *(char *)(a0->field_0x8 + v5) = 1;
label_1030f0990:
              a0->field_0x10 = v5 + 1;
            }
          }
        }
        else {
          a0->field_0x18 = v2 ^ 1;
        }
      }
      else {
        a0->field_0x19 = 1;
      }
    }
    if (a1 == v1)
      return;
  }
}
