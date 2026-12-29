// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::change_guide::trailing_newline_count
// Address: 0x102288c24; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvNtCs9gzNNEMJy83_12delta_runner12change_guide22trailing_newline_count(long a0,unsigned char *a1,long a2)
{
  unsigned char v1; // w11 | w9
  unsigned char v2; // w10
  unsigned char *v3; // x10 | x11 | x12 | x8
  unsigned int v4; // w9
  unsigned int v5; // w11
  unsigned char *v6; // x10 | x11 | x12 | x8
  
  if (a2) {
    a0 = 0;
    v3 = &a1[a2];
    do {
      v1 = v3[-1];
      v4 = (unsigned int)(char)v1;
      v6 = &v3[-1];
      if ((char)v1 < 0) {
        v2 = v3[-2];
        if ('\xc0' <= (char)v2) { // branch-flip
          v4 = (int)(char)v1 & 0x3fU | ((int)(char)v2 & 0x1fU) << 6;
          v6 = &v3[-2];
        }
        else {
          v6 = &v3[-3];
          v1 = *v6;
          if ('\xc0' <= (char)v1) // branch-flip
            v5 = (int)(char)v1 & 0xf;
          else {
            v6 = &v3[-4];
            v5 = v1 & 0x3f | (*v6 & 7) << 6;
          }
          v4 = v4 & 0x3f | (v2 & 0x3f | v5 << 6) << 6;
        }
      }
      v3 = v6;
    } while ((v4 == 10) && (a0 = a0 + 1, a1 != v3));
  }
  return a0;
}
