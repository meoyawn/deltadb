// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::tool_output::ToolOutputProjection>::from_retained_page
// Address: 0x1053c939c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs4_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_20ToolOutputProjection18from_retained_page(struct_103 *a0)
{
  long v1; // tmp_ldxn | x8
  long *v2; // x8
  
  __RNvMs9_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_14ToolOutputPage6render();
  v2 = a0->field_0x18;
  v1 = *v2;
  *v2 = v1 + -1;
  LORelease();
  if (v1 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&a0->field_0x18);
  }
  if (a0->field_0x0) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0->field_0x8,a0->field_0x0,1); // tail-call
    return;
  }
  return;
}
