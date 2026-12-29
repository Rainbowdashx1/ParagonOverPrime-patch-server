// Entry: 143822c10
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143822c10(longlong *param_1)

{
  char cVar1;
  uint uVar2;
  int iVar3;
  longlong lVar4;
  uint uVar5;
  
  func_0x0001433a1600();
  iVar3 = *(int *)((longlong)param_1 + 0xc);
  if (iVar3 < _DAT_1461958d4) {
    uVar5 = iVar3 >> 0x1f & 0xffff;
    uVar2 = iVar3 + uVar5;
    lVar4 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
            (longlong)(int)((uVar2 & 0xffff) - uVar5) * 0x18;
  }
  else {
    lVar4 = 0;
  }
  if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) != 0) {
    return;
  }
  lVar4 = (**(code **)(*param_1 + 0x160))(param_1);
  if (((((char)param_1[0x46] != '\0') || (*(char *)((longlong)param_1 + 0x231) == '\0')) ||
      (param_1[0x4b] != 0)) || (iVar3 = FUN_14339d740(param_1), iVar3 == 3)) goto LAB_143822cd4;
  cVar1 = *(char *)((longlong)param_1 + 0x231);
  if (cVar1 != '\x03') {
    if (cVar1 == '\x01') {
      if ((*(byte *)(lVar4 + 0x10d) & 0x10) == 0) goto LAB_143822cd4;
    }
    else if ((cVar1 != '\x02') || ((*(byte *)(lVar4 + 0x10d) & 0x10) != 0)) goto LAB_143822cd4;
  }
  (**(code **)(*param_1 + 0x710))(param_1);
LAB_143822cd4:
  lVar4 = (**(code **)(*param_1 + 0x638))(param_1);
  if ((((longlong *)param_1[0x26] != (longlong *)0x0) && (lVar4 != 0)) &&
     ((*(byte *)(lVar4 + 0x124) & 1) != 0)) {
    (**(code **)(*(longlong *)param_1[0x26] + 0x4b8))();
    FUN_14351d900(lVar4,param_1);
  }
  return;
}


