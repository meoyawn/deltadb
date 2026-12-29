// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::eol::tracked_crlf_text_has_crlf::<deltadb::rope::RopeSliceBytes<delta_collections::allocator::ArcAllocator>>
// Address: 0x1060880f0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

bool __RINvNtCs3D23YHuNlAj_7deltadb3eol26tracked_crlf_text_has_crlfINtNtB4_4rope14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEB4_(void *a0) // early-return x2
{
  char v1 [448]; // stack - 0x220
  unsigned char *v2; // x0
  unsigned char *v3; // x0
  long v4; // x1
  long v5; // x19
  long v6; // x20
  unsigned long v7; // x21
  unsigned long v8; // x22
  long v9; // x23
  unsigned char v10; // w24
  bool v11; // w27
  unsigned int v12; // w28
  unsigned __int128 v13; // x1:x0
  
  memcpy(v1,a0,0x1b8);
  v13 = __RNvXsg_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextB7_(v1);
  v4 = SUB168(v13,8);
  v3 = SUB168(v13,0);
  if (!v3)
    return 0;
  v11 = 0;
  v10 = 0;
  v12 = 0;
  v5 = 0;
  v7 = 0;
  v9 = 0;
  v8 = 0;
  v6 = 0;
  while( true ) {
    if (v4) {
      do {
        v2 = &v3[1];
        v10 = *v3;
        if (v11) {
          if (v10 != 10) {
            v5 += 1;
            goto label_106088194;
          }
          v11 = 0;
        }
        else {
label_106088194:
          if (v10 != 10) { // branch-flip
            if (v10 != 0xd) { // branch-flip
              if (v10 != 0x7f) {
                if (0x20 <= v10) {
label_1060881e8:
                  v11 = 0;
                  v8 += 1;
                  goto label_106088178;
                }
                if (v10 <= 0x1b) {
                  if (1 << (unsigned long)(v10 & 0x1f) & 0x8003700U) goto label_1060881e8;
                  if (!v10) {
                    v11 = 0;
                    v6 += 1;
                    v7 += 1;
                    goto label_106088178;
                  }
                }
              }
              v11 = 0;
              v7 += 1;
            }
            else {
              v11 = 1;
            }
          }
          else {
            v11 = 0;
            v9 += 1;
          }
        }
label_106088178:
        v4 -= 1;
        v3 = v2;
      } while (v4);
      v12 = 1;
    }
    v13 = __RNvXsg_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextB7_(v1);
    v4 = SUB168(v13,8);
    v3 = SUB168(v13,0);
    if (!v3) {
      if (v9)
        return (v5 == -(unsigned long)v11 && !v6) && v7 - (unsigned long)(v12 & v10 == 0x1a) <= v8 >> 7;
      return 0;
    }
  }
}
