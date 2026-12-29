// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::agent_messages::record_subthread_report
// Address: 0x102442f7c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner14agent_messages23record_subthread_report(mut a0: u64, mut a1: u64, mut a2: u8, mut a3: u8) // return-dupe x2
{
  let mut v1: u8; // stack - 0x4a | w2
  let mut v2: u8; // stack - 0x49 | w3
  let mut v3: *mut i64; // stack - 0x28 | x0 | x19
  let mut v4: u64; // stack - 0x48 | x0
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: *mut i64; // x0 | x19
  let mut v7: u64; // stack - 0x40 | x1
  let mut v8: *mut u8; // stack - 0x38 | x8
  let mut v9: *mut u8; // stack - 0x30 | x9
  
  v8 = &mut v1;
  v9 = &mut v2;
  v1 = a2;
  v2 = a3;
  v4 = a0;
  v7 = a1;
  v6 = __RNvCscGBhQFTJiu4_15delta_telemetry17installed_ingress() as *mut i64;
  if v6 == core::ptr::null_mut__ {
    return;
  }
  v3 = v6;
  __RINvMNtCscGBhQFTJiu4_15delta_telemetry8pipelineNtB3_16TelemetryIngress13enqueue_eventNtB3_13OutgoingEventNCINvB5_10emit_eventNtNtNtB5_6events15agent_messaging21AgentMessageSentEventNCNvNtCs9gzNNEMJy83_12delta_runner14agent_messages23record_subthread_report0E0EB2Z_(&mut v3,&mut v4);
  v5 = *v6;
  *v6 = v5 + -1;
  LORelease();
  if v5 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCscGBhQFTJiu4_15delta_telemetry8pipeline9TelemetryE9drop_slowBK_(&mut v3);
  return;
}
