
ulonglong FUN_141ca9d10(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  ulonglong uVar7;
  undefined1 auStack_18 [8];
  longlong *plStack_10;
  
  uVar5 = FUN_141cd7470(param_1 + 8,auStack_18);
  uVar6 = FUN_141cd6b70();
  uVar7 = FUN_141cd9620(uVar6,uVar5);
  if (plStack_10 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_10 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_10)(plStack_10);
      LOCK();
      piVar2 = (int *)((longlong)plStack_10 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plStack_10 + 8))(plStack_10,1);
      }
      uVar7 = uVar7 & 0xffff;
    }
  }
  return uVar7;
}

