// Requested: 1414a8090
// Entry: 1414a8090
// End: 1414a80f1
// Status: ok

undefined8 * FUN_1414a8090(longlong param_1,undefined8 *param_2)

{
  undefined8 uStack_18;
  undefined8 uStack_10;
  
  if (*(longlong *)(param_1 + 0x2248) == 0) {
    *param_2 = 0;
    param_2[1] = 0;
    return param_2;
  }
  uStack_18 = 0;
  uStack_10 = 0;
  FUN_141475d20(*(longlong *)(param_1 + 0x2248),&UNK_144b7bb18,&uStack_18);
  *param_2 = uStack_18;
  *(undefined4 *)(param_2 + 1) = (undefined4)uStack_10;
  *(undefined4 *)((longlong)param_2 + 0xc) = uStack_10._4_4_;
  return param_2;
}

