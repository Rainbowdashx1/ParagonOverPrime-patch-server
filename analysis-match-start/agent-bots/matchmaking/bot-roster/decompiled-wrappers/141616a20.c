// Requested: 141616a20
// Entry: 141616a20
// End: 141616bc2
// Status: ok

undefined8
FUN_141616a20(undefined8 param_1,undefined4 param_2,longlong param_3,undefined8 *param_4,
             undefined1 param_5,undefined1 param_6,undefined1 param_7)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 *puVar5;
  longlong lVar6;
  undefined8 uVar7;
  longlong lVar8;
  undefined8 uStack_a8;
  int iStack_a0;
  undefined4 uStack_9c;
  undefined8 uStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined8 *puStack_80;
  undefined8 *puStack_78;
  undefined1 auStack_70 [8];
  longlong *plStack_68;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined4 uStack_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined4 uStack_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  
  FUN_141532670(&uStack_98,param_1);
  FUN_141a581c0(auStack_70,param_1,uStack_98);
  puStack_78 = &uStack_90;
  uVar7 = 0;
  uStack_90 = 0;
  uStack_88 = 0;
  puVar5 = (undefined8 *)FUN_141cc0d30(auStack_70);
  puStack_80 = &uStack_a8;
  uStack_a8 = 0;
  iStack_a0 = *(int *)(puVar5 + 1);
  lVar8 = (longlong)iStack_a0;
  uVar4 = *puVar5;
  if (iStack_a0 == 0) {
    uStack_9c = 0;
  }
  else {
    FUN_1408132f0(&uStack_a8,iStack_a0,0);
    func_0x0001443f7454(uStack_a8,uVar4,lVar8 * 2);
  }
  lVar8 = FUN_1416162f0(param_1,param_2,uStack_98,param_7,&uStack_a8,&uStack_90,param_3,0);
  if (lVar8 != 0) {
    lVar6 = FUN_141baed60();
    if ((*(int *)(lVar6 + 0x38) <= *(int *)(*(longlong *)(lVar8 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar8 + 0x10) + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8)
        == lVar6 + 0x30)) {
      uStack_58 = *param_4;
      uStack_50 = param_4[1];
      uStack_48 = *(undefined4 *)(param_4 + 2);
      uStack_44 = *(undefined4 *)((longlong)param_4 + 0x14);
      uStack_40 = *(undefined4 *)(param_4 + 3);
      uStack_3c = *(undefined4 *)((longlong)param_4 + 0x1c);
      uStack_38 = *(undefined4 *)(param_4 + 4);
      uStack_34 = *(undefined4 *)((longlong)param_4 + 0x24);
      uStack_30 = *(undefined4 *)(param_4 + 5);
      uStack_2c = *(undefined4 *)((longlong)param_4 + 0x2c);
      uVar7 = FUN_1416171c0(lVar8,*(undefined1 *)(lVar8 + 0x3e4),&uStack_58,param_5,param_6,
                            param_3 != 0);
    }
  }
  if (plStack_68 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_68 + 1;
    lVar8 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_68)(plStack_68);
      LOCK();
      piVar2 = (int *)((longlong)plStack_68 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plStack_68 + 8))(plStack_68,1);
      }
    }
  }
  return uVar7;
}

