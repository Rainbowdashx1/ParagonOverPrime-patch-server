// Requested: 141a72c10
// Entry: 141a72c10
// End: 141a72db5
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_141a72c10(undefined8 param_1,longlong param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  uint uVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  uint uVar8;
  undefined1 auStackX_10 [8];
  longlong alStack_58 [2];
  undefined1 auStack_48 [8];
  longlong *plStack_40;
  undefined *puStack_38;
  undefined8 uStack_30;
  longlong *plStack_28;
  longlong lStack_20;
  undefined8 uStack_18;
  
  if (param_2 != 0) {
    iVar3 = *(int *)(param_2 + 0xc);
    if (iVar3 < _DAT_1461958d4) {
      uVar8 = iVar3 >> 0x1f & 0xffff;
      uVar4 = iVar3 + uVar8;
      lVar5 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
              (longlong)(int)((uVar4 & 0xffff) - uVar8) * 0x18;
    }
    else {
      lVar5 = 0;
    }
    if ((*(uint *)(lVar5 + 8) >> 0x1d & 1) == 0) {
      FUN_140ead510(param_2 + 0x250,alStack_58);
      plVar6 = (longlong *)FUN_143768bc0();
      lVar5 = *plVar6;
      puVar7 = (undefined8 *)FUN_141d7df70(auStackX_10,&UNK_144aab1a4,1);
      puVar7 = (undefined8 *)(**(code **)(lVar5 + 0x2b8))(plVar6,auStack_48,alStack_58,*puVar7);
      uStack_30 = *puVar7;
      plStack_28 = (longlong *)puVar7[1];
      if (plStack_28 != (longlong *)0x0) {
        *(int *)(plStack_28 + 1) = (int)plStack_28[1] + 1;
      }
      puStack_38 = &UNK_144604df8;
      lStack_20 = 0;
      uStack_18 = 0;
      func_0x0001438b3110(param_2,&puStack_38);
      puStack_38 = &UNK_144604df8;
      if (lStack_20 != 0) {
        FUN_141ca4720();
      }
      plVar6 = plStack_28;
      if (plStack_28 != (longlong *)0x0) {
        plVar1 = plStack_28 + 1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        if ((int)*plVar1 == 0) {
          (**(code **)*plStack_28)(plStack_28);
          piVar2 = (int *)((longlong)plVar6 + 0xc);
          *piVar2 = *piVar2 + -1;
          if (*piVar2 == 0) {
            (**(code **)(*plVar6 + 8))(plVar6,1);
          }
        }
      }
      if (plStack_40 != (longlong *)0x0) {
        plVar6 = plStack_40 + 1;
        *(int *)plVar6 = (int)*plVar6 + -1;
        if ((int)*plVar6 == 0) {
          (**(code **)*plStack_40)(plStack_40);
          piVar2 = (int *)((longlong)plStack_40 + 0xc);
          *piVar2 = *piVar2 + -1;
          if (*piVar2 == 0) {
            (**(code **)(*plStack_40 + 8))(plStack_40,1);
          }
        }
      }
      if (alStack_58[0] != 0) {
        FUN_141ca4720();
      }
      return 1;
    }
  }
  return 0;
}

