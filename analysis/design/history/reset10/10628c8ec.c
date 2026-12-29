// Generated c pseudocode; not original source.
// Address: 0x10628c8ec; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag14timeline_infos(void *a0)
{
  long *v1; // stack - 0x40 | x10 | x12
  long v2; // x9
  long v3; // d0
  unsigned long v4; // stack - 0x38 | x13
  long *v5; // stack - 0x30 | x12
  long v6; // stack - 0x28 | x11
  unsigned long v7; // stack - 0x20 | x9
  void *v8; // stack - 0x18 | x0
  
  v2 = ((long *)a0)[0x12];
  if (v2) {
    v1 = *(long **)(v2 + 0x10);
    v6 = (long)v1 + *(long *)(v2 + 0x18) + 1;
    v5 = &v1[1];
    v3 = *v1;
    v4 = CONCAT17(-(0 <= v3),CONCAT16(-('\0' <= (char)((unsigned long)v3 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v3 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v3 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v3 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v3 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v3 >> 8)),-('\0' <= (char)v3)))))))) & 0x8080808080808080;
    v7 = *(unsigned long *)(v2 + 0x28);
    v8 = a0;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterNtNtB15_5delta10TimelineIdNtNtB13_3dag15TrackedTimelineENCNvMsj_B4L_NtB4L_10HistoryDag14timeline_infos0EE9from_iterB15_(&v1);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
