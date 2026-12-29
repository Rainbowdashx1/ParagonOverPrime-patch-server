// Requested: 141616d40
// Entry: 141616d40
// End: 1416171be
// Status: ok

/* WARNING: Removing unreachable block (ram,0x000141616ec2) */
/* WARNING: Removing unreachable block (ram,0x000141616ecd) */
/* WARNING: Removing unreachable block (ram,0x000141616ed1) */
/* WARNING: Removing unreachable block (ram,0x00014161704c) */
/* WARNING: Heritage AFTER dead removal. Example location: s0xffffffffffffff28 : 0x000141617050 */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WARNING: Restarted to delay deadcode elimination for space: stack */

void FUN_141616d40(longlong *param_1,undefined1 param_2)

{
  int iVar1;
  uint uVar2;
  longlong lVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  longlong *plVar8;
  uint uVar9;
  longlong lVar10;
  undefined1 auStack_1d8 [32];
  undefined1 uStack_1b8;
  longlong *plStack_1a8;
  longlong *plStack_1a0;
  undefined1 *puStack_198;
  undefined1 uStack_188;
  undefined1 uStack_187;
  undefined8 uStack_180;
  undefined1 uStack_178;
  undefined *puStack_168;
  undefined8 auStack_158 [6];
  undefined1 uStack_128;
  undefined1 uStack_118;
  undefined1 uStack_117;
  undefined8 uStack_110;
  undefined1 uStack_108;
  undefined *puStack_f8;
  undefined8 uStack_f0;
  longlong *plStack_e8;
  undefined4 uStack_e0;
  undefined4 uStack_dc;
  undefined4 uStack_d8;
  undefined4 uStack_d4;
  undefined4 uStack_d0;
  undefined4 uStack_cc;
  undefined4 uStack_c8;
  undefined4 uStack_c4;
  undefined4 uStack_c0;
  undefined4 uStack_bc;
  undefined1 uStack_b8;
  undefined8 uStack_a8;
  undefined8 uStack_a0;
  undefined8 uStack_98;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  undefined4 uStack_80;
  undefined4 uStack_7c;
  undefined4 uStack_78;
  undefined4 uStack_74;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  undefined8 uStack_68;
  undefined8 uStack_60;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  ulonglong uStack_38;
  
  uStack_38 = _DAT_146061e68 ^ (ulonglong)auStack_1d8;
  plVar8 = (longlong *)param_1[0x45];
  if (plVar8 == (longlong *)0x0) goto LAB_141617199;
  lVar3 = FUN_141aef960();
  if ((*(int *)(plVar8[2] + 0x38) < *(int *)(lVar3 + 0x38)) ||
     (*(longlong *)(*(longlong *)(plVar8[2] + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8) !=
      lVar3 + 0x30)) goto LAB_141617199;
  lVar3 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar10 = *(longlong *)(lVar3 + 0x120);
  lVar3 = 0;
  if (lVar10 == 0) {
LAB_141616deb:
    lVar10 = 0;
  }
  else {
    lVar4 = FUN_141ad0c00();
    if ((*(int *)(*(longlong *)(lVar10 + 0x10) + 0x38) < *(int *)(lVar4 + 0x38)) ||
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8)
        != lVar4 + 0x30)) goto LAB_141616deb;
  }
  uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
  uStack_1b8 = 0;
  FUN_141a58d60(&uStack_68,uVar5,param_2,0);
  uStack_b8 = 1;
  if (lVar10 == 0) {
    uStack_117 = 1;
  }
  else {
    uStack_117 = *(undefined1 *)(lVar10 + 900);
  }
  uStack_80 = SUB84(param_1,0);
  uStack_7c = (undefined4)((ulonglong)param_1 >> 0x20);
  uStack_d8 = 0x444fa268;
  uStack_d4 = 1;
  uStack_d0 = uStack_80;
  uStack_cc = uStack_7c;
  uStack_78 = SUB84(plVar8,0);
  uStack_74 = (undefined4)((ulonglong)plVar8 >> 0x20);
  uStack_c8 = uStack_78;
  uStack_c4 = uStack_74;
  uStack_c0 = uStack_70;
  uStack_bc = uStack_6c;
  uStack_a8 = 0;
  uStack_a0 = uStack_f0;
  uStack_98 = 0;
  uStack_90 = uStack_e0;
  uStack_8c = uStack_dc;
  uStack_98 = 0;
  uStack_a8 = 0;
  uStack_b8 = 1;
  uStack_d4 = 1;
  uStack_d8 = 0x444fa268;
  plStack_e8 = (longlong *)0x0;
  puStack_f8 = &UNK_1415f8100;
  uStack_108 = 1;
  uStack_110 = 0;
  plVar7 = (longlong *)plVar8[0x8a];
  plStack_1a8 = param_1;
  plStack_1a0 = plVar8;
  uStack_118 = param_2;
  if (plVar7 == (longlong *)0x0) {
LAB_141617011:
    puStack_198 = &uStack_188;
    puStack_168 = &UNK_1415f8100;
    auStack_158[0] = 0;
    uStack_188 = param_2;
    uStack_187 = uStack_117;
    uStack_180 = uStack_110;
    uStack_178 = uStack_108;
    (*(code *)&UNK_140807c70)(&uStack_d8,auStack_158);
    uStack_128 = uStack_b8;
    uStack_a8 = uStack_68;
    uStack_a0 = uStack_60;
    uStack_90 = uStack_50;
    uStack_8c = uStack_4c;
    puVar6 = (undefined8 *)FUN_14178f2c0(plVar8,&plStack_1a8);
    plVar7 = (longlong *)FUN_141713f60(param_1,*puVar6,&uStack_a8,&uStack_188);
    if (plVar7 != (longlong *)0x0) {
      lVar10 = FUN_141acd920();
      if ((*(int *)(lVar10 + 0x38) <= *(int *)(plVar7[2] + 0x38)) &&
         (*(longlong *)(*(longlong *)(plVar7[2] + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8) ==
          lVar10 + 0x30)) goto LAB_1416170d7;
    }
  }
  else {
    iVar1 = *(int *)((longlong)plVar7 + 0xc);
    if (iVar1 < _DAT_1461958d4) {
      uVar9 = iVar1 >> 0x1f & 0xffff;
      uVar2 = iVar1 + uVar9;
      lVar10 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
               (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
    }
    else {
      lVar10 = 0;
    }
    if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) != 0) goto LAB_141617011;
    uStack_1b8 = 0;
    FUN_1433a7920(plVar7,&uStack_68,0,0);
    uStack_a8 = uStack_68;
    uStack_a0 = uStack_60;
    uStack_90 = uStack_50;
    uStack_8c = uStack_4c;
    FUN_1417012d0(*(undefined8 *)(plVar8[0x8a] + 0x788),&uStack_a8);
    FUN_143585320(param_1,plVar8[0x8a]);
    lVar10 = (**(code **)(*(longlong *)plVar8[0x8a] + 0x160))();
    lVar10 = *(longlong *)(lVar10 + 0x120);
    if (lVar10 != 0) {
      lVar4 = FUN_141ad0c00();
      if ((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar10 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
           (longlong)*(int *)(lVar4 + 0x38) * 8) == lVar4 + 0x30)) {
        plStack_1a0 = (longlong *)plVar8[0x8a];
        plStack_1a8 = plVar8;
        FUN_140be68a0(*(longlong *)(lVar10 + 0x270) + 0x2a0,&plStack_1a8);
      }
    }
    if (plVar7 != (longlong *)0x0) {
LAB_1416170d7:
      iVar1 = *(int *)((longlong)plVar7 + 0xc);
      if (iVar1 < _DAT_1461958d4) {
        uVar9 = iVar1 >> 0x1f & 0xffff;
        uVar2 = iVar1 + uVar9;
        lVar3 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
      }
      if ((*(uint *)(lVar3 + 8) >> 0x1d & 1) == 0) {
        (**(code **)(*plVar7 + 0x450))(plVar7,param_1);
        (**(code **)(*plVar8 + 0x450))(plVar8,param_1);
        FUN_1417a9890(plVar8,plVar7);
        func_0x0001438b2a90(plVar8,0);
        func_0x0001415c4a90(plVar7,1);
        func_0x0001438267b0(plVar7,plVar8);
        *(undefined1 *)(plVar7[0xf1] + 0x660) = *(undefined1 *)((longlong)plVar8 + 0x5ed);
      }
    }
  }
  if (puStack_f8 != (undefined *)0x0) {
    plVar8 = (longlong *)&uStack_d8;
    if (plStack_e8 != (longlong *)0x0) {
      plVar8 = plStack_e8;
    }
    (**(code **)(*plVar8 + 0x10))();
  }
LAB_141617199:
  FUN_1443f1b00(uStack_38 ^ (ulonglong)auStack_1d8);
  return;
}

