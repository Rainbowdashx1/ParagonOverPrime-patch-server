// Requested: 141af1ab0
// Entry: 141af1ab0
// End: 141af1b3f
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141af1ab0(longlong *param_1,undefined8 param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined1 auStack_28 [8];
  longlong *plStack_20;
  
  FUN_141c89bc0(auStack_28);
  FUN_14087ea20(auStack_28,param_2);
  lVar4 = *param_1;
  uVar5 = FUN_141f6db20(param_1,_DAT_1460ac6f8);
  (**(code **)(lVar4 + 0x220))(param_1,uVar5,auStack_28);
  if (plStack_20 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_20 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_20)(plStack_20);
      LOCK();
      piVar2 = (int *)((longlong)plStack_20 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plStack_20 + 8))(plStack_20,1);
      }
    }
  }
  return;
}

