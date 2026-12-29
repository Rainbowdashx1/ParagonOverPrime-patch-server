// Entry: 1419622a0
// Requested addresses: 1419622a0
// Status: ok

void FUN_1419622a0(longlong param_1,char param_2,longlong *param_3,longlong *param_4)

{
  char cVar1;
  longlong lVar2;
  undefined8 uVar3;
  longlong *aplStackX_8 [2];
  longlong *plStackX_18;
  longlong *plStackX_20;
  undefined1 auStack_38 [16];
  
  plStackX_18 = param_3;
  plStackX_20 = param_4;
  lVar2 = FUN_14153d080();
  if (lVar2 != 0) {
    uVar3 = FUN_140805450(auStack_38,param_3);
    cVar1 = FUN_14153f490(lVar2,uVar3);
    if (cVar1 != '\0') {
      if (param_2 == '\0') {
        aplStackX_8[0] = param_4;
        FUN_14105f9b0(param_1 + 0x330,aplStackX_8);
      }
      else {
        FUN_14151aa20(param_1 + 0x330,param_4);
      }
    }
  }
  (**(code **)(**(longlong **)(param_1 + 0x308) + 0x280))
            (*(longlong **)(param_1 + 0x308),*(int *)(param_1 + 0x338) < 1);
  if (*param_3 != 0) {
    FUN_141ca4720();
  }
  if (*param_4 != 0) {
    FUN_141ca4720();
  }
  return;
}


