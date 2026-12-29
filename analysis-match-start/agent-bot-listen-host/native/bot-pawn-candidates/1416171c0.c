// Entry: 1416171c0
// Status: ok

/* WARNING: Removing unreachable block (ram,0x0001416172e3) */
/* WARNING: Removing unreachable block (ram,0x0001416172ee) */
/* WARNING: Removing unreachable block (ram,0x0001416172f2) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1416171c0(longlong *param_1,undefined1 param_2,longlong *param_3,undefined1 param_4,
                  undefined1 param_5,char param_6)

{
  uint uVar1;
  int iVar2;
  longlong lVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  longlong *plVar8;
  longlong *plVar9;
  uint uVar10;
  undefined1 auStack_1a8 [32];
  undefined1 uStack_188;
  undefined8 auStack_178 [2];
  longlong *plStack_168;
  longlong *plStack_160;
  undefined4 uStack_158;
  undefined4 uStack_154;
  undefined4 uStack_150;
  undefined4 uStack_14c;
  undefined4 uStack_148;
  undefined4 uStack_144;
  undefined4 uStack_140;
  undefined4 uStack_13c;
  undefined1 uStack_138;
  undefined1 uStack_137;
  undefined8 uStack_130;
  undefined1 uStack_128;
  undefined *puStack_118;
  undefined8 uStack_110;
  longlong *plStack_108;
  undefined4 uStack_100;
  undefined4 uStack_fc;
  undefined4 uStack_f8;
  undefined4 uStack_f4;
  undefined4 uStack_f0;
  undefined4 uStack_ec;
  undefined4 uStack_e8;
  undefined4 uStack_e4;
  undefined4 uStack_e0;
  undefined4 uStack_dc;
  undefined1 uStack_d8;
  undefined8 uStack_c8;
  undefined8 uStack_c0;
  undefined8 uStack_b8;
  undefined4 uStack_b0;
  undefined4 uStack_ac;
  undefined *puStack_a8;
  undefined4 uStack_a0;
  undefined4 uStack_9c;
  undefined8 uStack_98;
  undefined1 uStack_68;
  ulonglong uStack_58;
  
  uStack_58 = _DAT_146061e68 ^ (ulonglong)auStack_1a8;
  plVar9 = (longlong *)param_1[0x45];
  if (plVar9 == (longlong *)0x0) goto LAB_141617642;
  lVar3 = FUN_141aef960();
  if ((*(int *)(plVar9[2] + 0x38) < *(int *)(lVar3 + 0x38)) ||
     (*(longlong *)(*(longlong *)(plVar9[2] + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8) !=
      lVar3 + 0x30)) goto LAB_141617642;
  lVar3 = 0;
  uStack_d8 = 1;
  uStack_158 = CONCAT31(uStack_158._1_3_,param_4);
  puStack_a8 = (undefined *)CONCAT44(uStack_f4,uStack_f8);
  uVar7 = CONCAT44(uStack_e4,uStack_e8);
  uStack_a0 = SUB84(param_1,0);
  uStack_9c = (undefined4)((ulonglong)param_1 >> 0x20);
  uStack_f8 = 0x44501d60;
  uStack_f4 = 1;
  uStack_f0 = uStack_a0;
  uStack_ec = uStack_9c;
  uStack_98._0_4_ = SUB84(plVar9,0);
  uStack_98._4_4_ = (undefined4)((ulonglong)plVar9 >> 0x20);
  uStack_e8 = (undefined4)uStack_98;
  uStack_e4 = uStack_98._4_4_;
  uStack_e0 = uStack_158;
  uStack_dc = uStack_154;
  uStack_c8 = 0;
  uStack_c0 = uStack_110;
  uStack_b8 = 0;
  uStack_b0 = uStack_100;
  uStack_ac = uStack_fc;
  uStack_b8 = 0;
  uStack_c8 = 0;
  uStack_d8 = 1;
  uStack_f4 = 1;
  uStack_f8 = 0x44501d60;
  plStack_108 = (longlong *)0x0;
  puStack_118 = &UNK_1415f8270;
  uStack_128 = 1;
  uStack_130 = 0;
  uStack_137 = param_5;
  plVar8 = (longlong *)plVar9[0x8a];
  plStack_168 = param_1;
  plStack_160 = plVar9;
  uStack_138 = param_2;
  uStack_98 = uVar7;
  if (plVar8 == (longlong *)0x0) {
LAB_141617426:
    lVar4 = FUN_141baed60();
    if ((*(int *)(lVar4 + 0x38) <= *(int *)(param_1[2] + 0x38)) &&
       (*(longlong *)(*(longlong *)(param_1[2] + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) ==
        lVar4 + 0x30)) {
      auStack_178[0] = *(undefined8 *)((longlong)param_1 + 0x3dc);
      if (param_6 != '\0') {
        puVar6 = (undefined8 *)FUN_14178f2c0(plVar9,&plStack_168);
        auStack_178[0] = *puVar6;
      }
      iVar2 = FUN_141d85670(auStack_178);
      if (iVar2 == 4) {
        uVar7 = (**(code **)(*param_1 + 0x160))(param_1);
        FUN_14153bcd0(uVar7);
        uVar7 = (**(code **)(*param_1 + 0x160))(param_1);
        puVar6 = (undefined8 *)
                 FUN_14152fe20(&plStack_168,uVar7,*(undefined8 *)((longlong)param_1 + 0x3dc));
        auStack_178[0] = *puVar6;
      }
      uStack_c8._0_2_ = CONCAT11(uStack_137,uStack_138);
      uStack_c0 = uStack_130;
      uStack_b8 = CONCAT71(uStack_b8._1_7_,uStack_128);
      puStack_a8 = puStack_118;
      uStack_98 = 0;
      if (puStack_118 != (undefined *)0x0) {
        plVar8 = (longlong *)&uStack_f8;
        if (plStack_108 != (longlong *)0x0) {
          plVar8 = plStack_108;
        }
        (**(code **)*plVar8)(plVar8,&uStack_98);
      }
      uStack_68 = uStack_d8;
      plStack_168 = (longlong *)*param_3;
      plStack_160 = (longlong *)param_3[1];
      uStack_158 = (undefined4)param_3[2];
      uStack_154 = *(undefined4 *)((longlong)param_3 + 0x14);
      uStack_150 = (undefined4)param_3[3];
      uStack_14c = *(undefined4 *)((longlong)param_3 + 0x1c);
      uStack_148 = (undefined4)param_3[4];
      uStack_144 = *(undefined4 *)((longlong)param_3 + 0x24);
      uStack_140 = (undefined4)param_3[5];
      uStack_13c = *(undefined4 *)((longlong)param_3 + 0x2c);
      plVar8 = (longlong *)FUN_141713f60(param_1,auStack_178[0],&plStack_168,&uStack_c8);
      if (plVar8 != (longlong *)0x0) {
        lVar4 = FUN_141acd920();
        if ((*(int *)(lVar4 + 0x38) <= *(int *)(plVar8[2] + 0x38)) &&
           (*(longlong *)(*(longlong *)(plVar8[2] + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) ==
            lVar4 + 0x30)) goto LAB_14161757f;
      }
    }
  }
  else {
    iVar2 = *(int *)((longlong)plVar8 + 0xc);
    if (iVar2 < _DAT_1461958d4) {
      uVar10 = iVar2 >> 0x1f & 0xffff;
      uVar1 = iVar2 + uVar10;
      lVar4 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar1 >> 0x10) * 8) +
              (longlong)(int)((uVar1 & 0xffff) - uVar10) * 0x18;
    }
    else {
      lVar4 = 0;
    }
    if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) != 0) goto LAB_141617426;
    uStack_188 = 0;
    FUN_1433a7920(plVar8,param_3,0,0);
    plStack_168 = (longlong *)*param_3;
    plStack_160 = (longlong *)param_3[1];
    uStack_158 = (undefined4)param_3[2];
    uStack_154 = *(undefined4 *)((longlong)param_3 + 0x14);
    uStack_150 = (undefined4)param_3[3];
    uStack_14c = *(undefined4 *)((longlong)param_3 + 0x1c);
    uStack_148 = (undefined4)param_3[4];
    uStack_144 = *(undefined4 *)((longlong)param_3 + 0x24);
    uStack_140 = (undefined4)param_3[5];
    uStack_13c = *(undefined4 *)((longlong)param_3 + 0x2c);
    FUN_1417012d0(*(undefined8 *)(plVar9[0x8a] + 0x788),&plStack_168);
    FUN_143585320(param_1,plVar9[0x8a]);
    lVar4 = (**(code **)(*(longlong *)plVar9[0x8a] + 0x160))();
    lVar4 = *(longlong *)(lVar4 + 0x120);
    if (lVar4 != 0) {
      lVar5 = FUN_141ad0c00();
      if ((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar4 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar4 + 0x10) + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8
           ) == lVar5 + 0x30)) {
        plStack_160 = (longlong *)plVar9[0x8a];
        plStack_168 = plVar9;
        FUN_140be68a0(*(longlong *)(lVar4 + 0x270) + 0x2a0,&plStack_168);
      }
    }
    if (plVar8 != (longlong *)0x0) {
LAB_14161757f:
      iVar2 = *(int *)((longlong)plVar8 + 0xc);
      if (iVar2 < _DAT_1461958d4) {
        uVar10 = iVar2 >> 0x1f & 0xffff;
        uVar1 = iVar2 + uVar10;
        lVar3 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar1 >> 0x10) * 8) +
                (longlong)(int)((uVar1 & 0xffff) - uVar10) * 0x18;
      }
      if ((*(uint *)(lVar3 + 8) >> 0x1d & 1) == 0) {
        (**(code **)(*plVar8 + 0x450))(plVar8,param_1);
        (**(code **)(*plVar9 + 0x450))(plVar9,param_1);
        FUN_1417a9890(plVar9,plVar8);
        func_0x0001438b2a90(plVar9,0);
        func_0x0001415c4a90(plVar8,1);
        func_0x0001438267b0(plVar8,plVar9);
        *(undefined1 *)(plVar8[0xf1] + 0x660) = *(undefined1 *)((longlong)plVar9 + 0x5ed);
      }
    }
  }
  if (puStack_118 != (undefined *)0x0) {
    plVar9 = (longlong *)&uStack_f8;
    if (plStack_108 != (longlong *)0x0) {
      plVar9 = plStack_108;
    }
    (**(code **)(*plVar9 + 0x10))();
  }
LAB_141617642:
  FUN_1443f1b00(uStack_58 ^ (ulonglong)auStack_1a8);
  return;
}


