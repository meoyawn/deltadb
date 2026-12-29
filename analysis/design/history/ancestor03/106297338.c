// Generated c pseudocode; not original source.
// Address: 0x106297338; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag24timeline_origin_versions(unsigned long a0) // return-dupe x2
{
  unsigned long v1; // tmp
  int v2; // tmp
  undefined8 v3; // stack - 0x88 | x19
  char v4 [16]; // q0 | ram 0x109948800 | stack - 0x90 | x19 | x21 | x22 | x9
  long v5; // stack - 0x60 | stack - 0x68 | x10 | x11
  unsigned long v6; // x1
  long *v7; // x21
  long *v8; // x22
  long *v9; // x22
  unsigned long v10; // x24
  long v11; // d0 | stack - 0x68 | stack - 0x78 | x1 | x11 | x20
  long v12; // d0
  char v13 [16]; // q1 | ram 0x109948810 | stack - 0x80 | x20
  long v14; // stack - 0x60 | x10
  long v15; // stack - 0x58 | stack - 0x68 | x11 | x8
  long v16; // stack - 0x50 | x8
  char *v17; // sp | stack - 0x48 | x8
  
  memcpy(&v4,&dat_109948800,0x10);
  memcpy(&v13,&dat_109948810,0x10);
  __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag28timeline_origin_requirements(&v5);
  v11 = v5;
  v16 = v14 + v15 * 0x48;
  v5 = v14;
  v15 = v11;
  v17 = v4;
  __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1b_3map3MapINtNtB4_9into_iter8IntoIterTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtB2N_7history14HistoryVersionEENCNvMsj_NtB3t_3dagNtB47_10HistoryDag24timeline_origin_versions0ENCB41_s_0EB3r_EB2N_(a0,&v5,v6);
  v3 = *(unsigned long *)&v4[8];
  if (!*(unsigned long *)&v4[8])
    return;
  if (*(unsigned long *)&v13[8]) {
    v8 = (long *)(*(unsigned long *)v4 + 8);
    v11 = *(long *)*(unsigned long *)v4;
    v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
    v7 = (long *)*(unsigned long *)v4;
    v11 = *(unsigned long *)&v13[8];
    do {
      while (!v10) {
        v9 = &v8[1];
        v12 = *v8;
        v7 = &v7[-0x28];
        v10 = CONCAT17(-(0 <= v12),CONCAT16(-('\0' <= (char)((unsigned long)v12 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v12 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v12 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v12 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v12 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v12 >> 8)),-('\0' <= (char)v12)))))))) & 0x8080808080808080;
        v8 = v9;
      }
      v1 = (v10 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v10 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v2 = (unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3;
      if (2 <= (unsigned long)v7[-v2 * 5L + -1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7[-v2 * 5L + -5],v7[-v2 * 5L + -1] << 5,8);
      v10 = v10 - 1 & v10;
      v11 -= 1;
    } while (v11);
  }
  v11 = v3 * 0x29 + 0x31;
  if (!v11)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v4 + v3 * -0x28 + -0x28,v11,8);
  return;
}
