// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::range_contains_visible_text
// Address: 0x1025fe010; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCs8IpwkmZUuEM_11thread_view27range_contains_visible_text(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4)
{
  unsigned char *v1; // x9
  unsigned int v2; // w10 | w11
  unsigned char v3; // w8
  unsigned int v4; // w11
  unsigned char *v5; // x0 | x8
  char v6 [440]; // stack - 0x1e8
  unsigned char *v7; // x0 | x8
  long v8; // x1
  unsigned __int128 v9; // x1:x0
  
  if (a3 <= a1)
    a3 = a1;
  if (a2 <= a4)
    a4 = a2;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15chunks_in_range(v6,a0,a3,a4,0x1096365f8);
  v9 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8IpwkmZUuEM_11thread_view(v6);
  v8 = SUB168(v9,8);
  v7 = SUB168(v9,0);
  while( true ) {
    if (!v7)
      return 0;
    if (v8) {
      v1 = &v7[v8];
      do {
        v2 = *v7;
        v5 = &v7[1];
        if ((char)*v7 < '\0') {
          if (0xe0 <= v2) { // branch-flip
            v4 = v7[2] & 0x3f | (v7[1] & 0x3f) << 6;
            if (0xf0 <= v2) { // branch-flip
              v2 = v7[3] & 0x3f | v4 << 6 | (v2 & 7) << 0x12;
              v5 = &v7[4];
            }
            else {
              v2 = v4 | (v2 & 0x1f) << 0xc;
              v5 = &v7[3];
            }
          }
          else {
            v2 = v7[1] & 0x3f | (v2 & 0x1f) << 6;
            v5 = &v7[2];
          }
        }
        v7 = v5;
        if ((5 <= v2 - 9) && (v2 != 0x20)) {
          if (v2 <= 0x84)
            return 1;
          v4 = v2 >> 8;
          if (0x20 <= v4) { // branch-flip
            if (v4 == 0x20) {
              v3 = (unsigned char)WHITESPACE_MAP[v2 & 0xffUL] >> 1;
              goto label_1025fe080;
            }
            if (v4 != 0x30)
              return 1;
            if (v2 != 0x3000)
              return 1;
          }
          else if (v4) { // branch-flip
            if (v4 != 0x16)
              return 1;
            if (v2 != 0x1680)
              return 1;
          }
          else {
            v3 = (unsigned char)WHITESPACE_MAP[v2 & 0xffUL];
label_1025fe080:
            if (!(v3 & 1))
              return 1;
          }
        }
      } while (v7 != v1);
    }
    v9 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8IpwkmZUuEM_11thread_view(v6);
    v8 = SUB168(v9,8);
    v7 = SUB168(v9,0);
  }
}
