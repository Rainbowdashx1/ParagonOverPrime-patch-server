// Entry: 143585260
// Status: ok

void FUN_143585260(longlong *param_1)

{
  if ((longlong *)param_1[0x4a] == (longlong *)0x0) {
    return;
  }
  (**(code **)(*(longlong *)param_1[0x4a] + 0x668))();
                    /* WARNING: Could not recover jumptable at 0x00014358528b. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*param_1 + 0x6b0))(param_1,0);
  return;
}


