// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::skill_command_range
// Address: 0x1051facc0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsd3o7nXBhynO_6thread19skill_command_range(unsigned long *a0,unsigned long a1,long a2,void *a3)
{
  unsigned char v1; // w11
  unsigned char *v2; // stack - 0x68 | x10 | x11 | x8 | x9
  long v3 [3]; // stack - 0x238 | x8
  unsigned int v4; // w0 | w21 | w8 | w9
  unsigned int v5; // w0 | w8
  unsigned long v6; // x0 | x22 | x25 | x8
  unsigned char *v7; // stack - 0x78 | stack - 0x80 | x0 | x10 | x11 | x8 | x9
  unsigned long v8; // x0 | x22
  unsigned long v9; // x0 | x21
  unsigned char v10; // w0 | w10 | w8
  unsigned char v11; // w10 | w11
  long v12; // x24
  bool v13; // w26
  unsigned __int128 v14; // x1:x0
  int v15; // stack - 0x220 | w8
  unsigned char *v16; // stack - 0x80 | x0
  unsigned char *v17; // stack - 0x78 | x10 | x11 | x8 | x9
  unsigned char *v18; // stack - 0x70 | x8
  unsigned char *v19; // stack - 0x68 | x10 | x11 | x8 | x9
  
  if ((__RNvCswNYa5su7Pa_12agent_skills21is_land_request_skill(a3) & 1) && (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2,0x1090f13aa,0x1d))) {
    if (a2 + 0x1d != __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1)) {
      __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14chars_in_range(v3,a1,a2 + 0x1d,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1));
      v6 = __RNCNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB7_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14chars_in_ranges_0Csd3o7nXBhynO_6thread(v3);
      v4 = v6;
      if ((v4 == 0xffffffff) || (((v4 != 0x20 && (5 <= v4 - 9)) && ((v4 <= 0x84 || (!(__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data11white_space6lookup(v6) & 1))))))) goto label_1051fad84;
    }
    a0[1] = a2;
    a0[2] = a2 + 0x1d;
label_1051fb05c:
    v6 = 1;
  }
  else {
label_1051fad84:
    if ((__RNvCswNYa5su7Pa_12agent_skills19is_delta_help_skill(a3) & 1) && (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2,0x1090f13c7,1))) {
      if (a2) {
        __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot23reversed_chars_in_range(v3,a1,0,a2);
        while( true ) {
          if (v16) {
            if (v16 != v17) {
              v10 = v17[-1];
              v8 = (char)v10;
              v7 = &v17[-1];
              v2 = v19;
              if ('\0' <= (char)v10) goto label_1051faef4;
              v10 = v17[-2];
              v7 = &v17[-2];
              if ('\xc0' <= (char)v10) goto label_1051faed8;
              v11 = v17[-3];
              v7 = &v17[-3];
              if ('\xc0' <= (char)v11) goto label_1051faee0;
              v17 = &v17[-4];
              v1 = *v17;
              goto label_1051faecc;
            }
            v16 = NULL;
          }
          if (v3[0] == -1) goto label_1051fae24;
          v14 = __RNvXsi_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_23ReversedRopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCsd3o7nXBhynO_6thread(v3);
          v7 = SUB168(v14,0);
          if (!v7) break;
          v17 = &v7[SUB168(v14,8)];
          v16 = v7;
        }
        if ((v3[0] != -1) && (v15))
          v15 = 0;
        v3[0] = -1;
label_1051fae24:
        if ((v18) && (v18 != v19)) {
          v10 = v19[-1];
          v8 = (char)v10;
          v7 = v17;
          v2 = &v19[-1];
          if ((char)v10 <= '\xff') {
            v10 = v19[-2];
            v2 = &v19[-2]; // branch-flip
            if ('\xc0' <= (char)v10) {
label_1051faed8:
              v19 = v2;
              v17 = v7;
              v5 = v8;
              v4 = v10 & 0x1f;
            }
            else {
              v11 = v19[-3];
              v2 = &v19[-3]; // branch-flip
              if ('\xc0' <= (char)v11) {
label_1051faee0:
                v19 = v2;
                v17 = v7;
                v5 = v8;
                v4 = v11 & 0xf;
              }
              else {
                v19 = &v19[-4];
                v1 = *v19;
label_1051faecc:
                v5 = v8;
                v4 = v11 & 0x3f | (v1 & 7) << 6;
              }
              v4 = v10 & 0x3f | v4 << 6;
            }
            v8 = v5 & 0x3f | v4 << 6;
            v7 = v17;
            v2 = v19;
          }
label_1051faef4:
          v19 = v2;
          v17 = v7;
          v4 = v8;
          if (((v4 - 9 <= 4) || (v4 == 0x20)) || ((0x85 <= v4 && (__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data11white_space6lookup(v8) & 1)))) goto label_1051faf00;
        }
        goto label_1051faf68;
      }
label_1051faf00:
      v12 = 5;
      v6 = 0x1090f13ca;
      if (!__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2 + 1,0x1090f13ca,5))
        v6 = 0x1090f13cf;
      v13 = 1;
      v8 = a2 + 6;
      if (v8 <= (unsigned long)__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1)) {
label_1051fafc0:
        if (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2 + 1,v6,v12)) {
          if ((unsigned long)__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1) <= v8) goto label_1051fb058;
          __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14chars_in_range(v3,a1,v8,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1));
          v9 = __RNCNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB7_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14chars_in_ranges_0Csd3o7nXBhynO_6thread(v3);
          v4 = v9;
          if (v4 != 0xffffffff) {
            if (v13) {
              if ((0x1a <= (v4 & 0x1fffdf) - 0x41) && (10 <= v4 - 0x30)) {
                if (0xaa <= v4) { // branch-flip
                  if ((!(__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data10alphabetic11lookup_slow(v4) & 1)) && ((v4 <= 0xb1 || (!(__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data1n11lookup_slow(v9) & 1))))) goto label_1051fb058;
                }
                else if (v4 != 0x5f) {
label_1051fb058:
                  a0[1] = a2;
                  a0[2] = v8;
                  goto label_1051fb05c;
                }
              }
            }
            else {
              if ((v4 - 9 <= 4) || (v4 == 0x20)) goto label_1051fb058;
              if (0x85 <= v4) {
                v5 = v4 >> 8;
                if (0x20 <= v5) { // branch-flip
                  if (v5 == 0x20) {
                    v10 = (unsigned char)WHITESPACE_MAP[v9 & 0xff] >> 1;
                    goto label_1051fb12c;
                  }
                  if ((v5 == 0x30) && (v4 == 0x3000)) goto label_1051fb058;
                }
                else if (v5) { // branch-flip
                  if ((v5 == 0x16) && (v4 == 0x1680)) goto label_1051fb058;
                }
                else {
                  v10 = (unsigned char)WHITESPACE_MAP[v9 & 0xff];
label_1051fb12c:
                  if (v10 & 1) goto label_1051fb058;
                }
              }
            }
          }
        }
      }
    }
    else {
label_1051faf68:
      if ((__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2,0x1090f13c8,1) & 1) || (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2,0x1090f13c9,1))) {
        v13 = 0;
        v6 = ((unsigned long *)a3)[6];
        v12 = ((long *)a3)[7];
        v8 = v12 + a2 + 1;
        if (v8 <= (unsigned long)__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1)) goto label_1051fafc0;
      }
    }
    v6 = 0;
  }
  *a0 = v6;
  return;
}
