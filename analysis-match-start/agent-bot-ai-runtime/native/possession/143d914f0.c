// Entry: 143d914f0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143d914f0(longlong *param_1)

{
  uint uVar1;
  int iVar2;
  undefined8 uVar3;
  longlong lVar4;
  uint uVar5;
  
  FUN_1435856f0();
  if ((*(byte *)(param_1 + 0x5a) & 0x20) != 0) {
    iVar2 = *(int *)((longlong)param_1 + 0xc);
    if (iVar2 < _DAT_1461958d4) {
      uVar5 = iVar2 >> 0x1f & 0xffff;
      uVar1 = iVar2 + uVar5;
      lVar4 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar1 >> 0x10) * 8) +
              (longlong)(int)((uVar1 & 0xffff) - uVar5) * 0x18;
    }
    else {
      lVar4 = 0;
    }
    if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) == 0) {
      iVar2 = FUN_14339d740(param_1);
      if (iVar2 != 3) {
        (**(code **)(*param_1 + 0x708))(param_1);
      }
    }
  }
  if (param_1[0x5c] == 0) {
    uVar3 = FUN_143e099a0();
    lVar4 = (**(code **)(*param_1 + 0x620))(param_1,uVar3);
    param_1[0x5c] = lVar4;
  }
  if (param_1[0x5f] == 0) {
    uVar3 = FUN_143e08790();
    lVar4 = (**(code **)(*param_1 + 0x620))(param_1,uVar3);
    param_1[0x5f] = lVar4;
  }
  return;
}


