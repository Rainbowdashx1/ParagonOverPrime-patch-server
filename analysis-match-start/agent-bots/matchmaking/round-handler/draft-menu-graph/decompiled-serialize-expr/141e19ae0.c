// Entry: 141e19ae0
// Requested addresses: 141e19ae0
// Status: ok

undefined1 FUN_141e19ae0(longlong *param_1,uint *param_2,longlong *param_3)

{
  undefined4 uVar1;
  undefined1 uVar2;
  char cVar3;
  ushort uVar4;
  longlong *plVar5;
  undefined6 uVar6;
  int iVar7;
  longlong lVar8;
  uint uVar9;
  longlong lVar10;
  uint uVar11;
  ulonglong uVar12;
  undefined8 uStackX_8;
  undefined8 uStack_38;
  
  if ((*(byte *)(param_3 + 5) & 1) == 0) {
    uStackX_8 = CONCAT71(uStackX_8._1_7_,*(undefined1 *)((longlong)(int)*param_2 + param_1[0xc]));
  }
  plVar5 = (longlong *)param_3[1];
  if ((undefined1 *)plVar5[1] < (undefined1 *)*plVar5 + 1) {
    (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,1);
  }
  else {
    uStackX_8 = CONCAT71(uStackX_8._1_7_,*(undefined1 *)*plVar5);
    *plVar5 = *plVar5 + 1;
  }
  if ((*(byte *)(param_3 + 5) & 2) == 0) {
    *(undefined1 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined1)uStackX_8;
  }
  uVar9 = *param_2;
  uVar11 = uVar9 + 1;
  uVar12 = (ulonglong)uVar11;
  *param_2 = uVar11;
  lVar8 = param_1[0xc];
  lVar10 = (longlong)(int)uVar11;
  uVar2 = *(undefined1 *)(lVar8 + -1 + lVar10);
  uVar1 = uStackX_8._4_4_;
  uVar6 = uStackX_8._2_6_;
  switch(uVar2) {
  case 0:
  case 1:
  case 2:
  case 0x33:
  case 0x48:
  case 0x6c:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(ulonglong *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x128))(param_3,&uStackX_8);
    goto code_r0x000141e19f03;
  case 3:
  case 5:
  case 8:
  case 10:
  case 0xb:
  case 0xc:
  case 0xd:
  case 0xe:
  case 0x10:
  case 0x11:
  case 0x15:
  case 0x16:
  case 0x17:
  case 0x25:
  case 0x26:
  case 0x27:
  case 0x28:
  case 0x2a:
  case 0x2d:
  case 0x30:
  case 0x32:
  case 0x37:
  case 0x3a:
  case 0x3c:
  case 0x3e:
  case 0x40:
  case 0x41:
  case 0x47:
  case 0x49:
  case 0x4a:
  case 0x4d:
  case 0x53:
  case 0x56:
  case 0x57:
  case 0x58:
  case 0x59:
  case 0x5a:
  case 0x5e:
  case 0x66:
    break;
  case 4:
  case 0x4e:
  case 0x4f:
  case 0x51:
  case 0x5d:
  case 0x67:
  case 0x6d:
    goto code_r0x000141e1afac;
  case 6:
  case 0x1d:
  case 0x4c:
  case 0x5b:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uVar1,*(undefined4 *)(lVar10 + lVar8));
    }
    goto code_r0x000141e1a28b;
  case 7:
  case 0x18:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uVar1,*(undefined4 *)(lVar10 + lVar8));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    goto code_r0x000141e1afac;
  case 9:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT62(uVar6,*(undefined2 *)(lVar10 + lVar8));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined2 *)plVar5[1] < (undefined2 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,2);
      }
      else {
        FUN_141d78c20(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT62(uStackX_8._2_6_,*(undefined2 *)*plVar5);
      *plVar5 = *plVar5 + 2;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined2 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined2)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 2;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT71(uStackX_8._1_7_,
                           *(undefined1 *)((longlong)(int)(uVar9 + 2) + param_1[0xc]));
    }
    goto code_r0x000141e1ae11;
  case 0xf:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(ulonglong *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x128))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    *param_2 = *param_2 + 8;
    goto code_r0x000141e1af9a;
  case 0x12:
  case 0x19:
  case 0x1a:
    (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((uint *)plVar5[1] < (uint *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = (ulonglong)*(uint *)*plVar5;
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    uStackX_8 = 0;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(ulonglong *)((longlong)(int)(uVar9 + 4) + param_1[0xc]);
    }
    (**(code **)(*param_3 + 0x128))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
code_r0x000141e19eac:
    *param_2 = *param_2 + 8;
    goto code_r0x000141e1afac;
  case 0x13:
  case 0x2e:
  case 0x52:
  case 0x54:
  case 0x55:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(ulonglong *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x130))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 8;
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      FUN_141e11c50((longlong)(int)uVar9 + param_1[0xc]);
    }
    goto code_r0x000141e1afac;
  case 0x14:
  case 0x43:
  case 0x44:
  case 0x5c:
  case 0x5f:
  case 0x60:
  case 0x62:
    goto code_r0x000141e1af9a;
  case 0x1b:
  case 0x45:
    uStackX_8._0_4_ = 0;
    uStackX_8._4_4_ = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8._4_4_ = *(undefined4 *)(lVar10 + 8 + lVar8);
      uStack_38._0_4_ = (undefined4)*(undefined8 *)(lVar10 + lVar8);
      uStackX_8._0_4_ = (undefined4)uStack_38;
    }
    (**(code **)(*param_3 + 0x140))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      uVar9 = *param_2;
      uStack_38 = CONCAT44((undefined4)uStackX_8,(undefined4)uStackX_8);
      lVar8 = param_1[0xc];
      *(undefined8 *)((int)uVar9 + lVar8) = uStack_38;
      *(undefined4 *)((longlong)(int)uVar9 + 8 + lVar8) = uStackX_8._4_4_;
    }
    *param_2 = *param_2 + 0xc;
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x16);
    break;
  case 0x1c:
  case 0x46:
  case 0x68:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(undefined8 *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x130))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 8;
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      FUN_141e11c50((longlong)(int)uVar9 + param_1[0xc]);
    }
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x16);
    break;
  case 0x1e:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uVar1 = *(undefined4 *)(lVar10 + lVar8);
      goto code_r0x000141e1a739;
    }
    goto code_r0x000141e1a73e;
  case 0x1f:
    do {
      if ((*(byte *)(param_3 + 5) & 1) == 0) {
        uStackX_8 = CONCAT71(uStackX_8._1_7_,*(undefined1 *)((int)uVar12 + lVar8));
      }
      plVar5 = (longlong *)param_3[1];
      if ((undefined1 *)plVar5[1] < (undefined1 *)*plVar5 + 1) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,1);
      }
      else {
        uStackX_8 = CONCAT71(uStackX_8._1_7_,*(undefined1 *)*plVar5);
        *plVar5 = *plVar5 + 1;
      }
      if ((*(byte *)(param_3 + 5) & 2) == 0) {
        *(undefined1 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined1)uStackX_8;
      }
      uVar9 = *param_2 + 1;
      uVar12 = (ulonglong)uVar9;
      *param_2 = uVar9;
      lVar8 = param_1[0xc];
    } while (*(char *)((longlong)(int)uVar9 + -1 + lVar8) != '\0');
    break;
  case 0x20:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(undefined8 *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x130))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 8;
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      FUN_141e11c50((longlong)(int)uVar9 + param_1[0xc]);
    }
    break;
  case 0x21:
  case 0x4b:
    uStackX_8._0_4_ = 0;
    uStackX_8._4_4_ = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8._4_4_ = *(undefined4 *)(lVar10 + 8 + lVar8);
      uStack_38._0_4_ = (undefined4)*(undefined8 *)(lVar10 + lVar8);
      uStackX_8._0_4_ = (undefined4)uStack_38;
    }
    (**(code **)(*param_3 + 0x140))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      uVar9 = *param_2;
      uStack_38 = CONCAT44((undefined4)uStackX_8,(undefined4)uStackX_8);
      lVar8 = param_1[0xc];
      *(undefined8 *)((int)uVar9 + lVar8) = uStack_38;
      *(undefined4 *)((longlong)(int)uVar9 + 8 + lVar8) = uStackX_8._4_4_;
    }
    *param_2 = *param_2 + 0xc;
    break;
  case 0x22:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uVar1,*(undefined4 *)(lVar10 + lVar8));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
code_r0x000141e1a28b:
    plVar5 = (longlong *)param_3[1];
    if ((uint *)plVar5[1] < (uint *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = (ulonglong)*(uint *)*plVar5;
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    break;
  case 0x23:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uVar1,*(undefined4 *)(lVar10 + lVar8));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
code_r0x000141e1a672:
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    goto code_r0x000141e1a695;
  case 0x24:
  case 0x2c:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT71(uStackX_8._1_7_,*(undefined1 *)(lVar10 + lVar8));
    }
    plVar5 = (longlong *)param_3[1];
    if ((byte *)plVar5[1] < (byte *)*plVar5 + 1) {
      (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,1);
    }
    else {
      uStackX_8 = (ulonglong)*(byte *)*plVar5;
      *plVar5 = *plVar5 + 1;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined1 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined1)uStackX_8;
    }
    *param_2 = *param_2 + 1;
    break;
  case 0x29:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT71(uStackX_8._1_7_,*(undefined1 *)(lVar10 + lVar8));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined1 *)plVar5[1] < (undefined1 *)*plVar5 + 1) {
      (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,1);
    }
    else {
      uStackX_8 = CONCAT71(uStackX_8._1_7_,*(undefined1 *)*plVar5);
      *plVar5 = *plVar5 + 1;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined1 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined1)uStackX_8;
    }
    *param_2 = *param_2 + 1;
    cVar3 = *(char *)(param_1[0xc] + -1 + (longlong)(int)*param_2);
    if (cVar3 == '\x01') {
      (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    }
    else {
      if ((cVar3 == '\x02') || (cVar3 == '\x03')) goto code_r0x000141e1afac;
      if (cVar3 != '\x04') break;
      uStackX_8 = 0;
      if ((*(byte *)(param_3 + 5) & 1) == 0) {
        uStackX_8 = *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]);
      }
      (**(code **)(*param_3 + 0x130))(param_3,&uStackX_8);
      if ((*(byte *)(param_3 + 5) & 2) == 0) {
        *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
      }
      uVar9 = *param_2;
      *param_2 = uVar9 + 8;
      if ((*(byte *)(param_3 + 5) & 2) == 0) {
        FUN_141e11c50((longlong)(int)uVar9 + param_1[0xc]);
      }
    }
    goto code_r0x000141e1af9a;
  case 0x2b:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uVar1,*(undefined4 *)(lVar10 + lVar8));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) goto code_r0x000141e1a672;
    uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
    *plVar5 = *plVar5 + 4;
code_r0x000141e1a695:
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uVar1 = *(undefined4 *)((longlong)(int)(uVar9 + 4) + param_1[0xc]);
code_r0x000141e1a739:
      uStackX_8 = CONCAT44(uStackX_8._4_4_,uVar1);
    }
code_r0x000141e1a73e:
    plVar5 = (longlong *)param_3[1];
    if ((uint *)plVar5[1] < (uint *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = (ulonglong)*(uint *)*plVar5;
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    break;
  case 0x2f:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(undefined8 *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x130))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 8;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 8) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x30);
    break;
  case 0x31:
    lVar8 = FUN_141f8b6f0(param_1);
    if ((lVar8 == 0) || (((*(byte *)(param_3 + 5) & 1) == 0 || (0x12e < (int)param_3[8])))) {
      (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    }
    else {
      uStackX_8 = 0;
      (**(code **)(*param_3 + 0x128))(param_3,&uStackX_8);
      if ((*(byte *)(param_3 + 5) & 2) == 0) {
        *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
      }
      *param_2 = *param_2 + 8;
    }
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x32);
    break;
  case 0x34:
    do {
      if ((*(byte *)(param_3 + 5) & 1) == 0) {
        uStackX_8 = CONCAT62(uStackX_8._2_6_,*(undefined2 *)((int)uVar12 + lVar8));
      }
      plVar5 = (longlong *)param_3[1];
      if ((undefined2 *)plVar5[1] < (undefined2 *)*plVar5 + 1) {
        if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
          (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,2);
        }
        else {
          FUN_141d78c20(param_3,&uStackX_8);
        }
      }
      else {
        uStackX_8 = CONCAT62(uStackX_8._2_6_,*(undefined2 *)*plVar5);
        *plVar5 = *plVar5 + 2;
      }
      if ((*(byte *)(param_3 + 5) & 2) == 0) {
        *(undefined2 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined2)uStackX_8;
      }
      uVar9 = *param_2 + 2;
      *param_2 = uVar9;
      lVar8 = param_1[0xc];
      uVar12 = (ulonglong)(int)uVar9;
    } while ((*(char *)((uVar12 - 1) + lVar8) != '\0') ||
            (uVar12 = (ulonglong)uVar9, *(char *)((longlong)(int)uVar9 + -2 + lVar8) != '\0'));
    break;
  case 0x35:
  case 0x36:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(ulonglong *)(lVar10 + lVar8);
    }
    plVar5 = (longlong *)param_3[1];
    if ((ulonglong *)plVar5[1] < (ulonglong *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,8);
      }
      else {
        FUN_141d78cf0(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = *(ulonglong *)*plVar5;
      *plVar5 = *plVar5 + 8;
    }
code_r0x000141e19f03:
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    *param_2 = *param_2 + 8;
    break;
  case 0x38:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT71(uStackX_8._1_7_,*(undefined1 *)(lVar10 + lVar8));
    }
code_r0x000141e1ae11:
    plVar5 = (longlong *)param_3[1];
    if ((undefined1 *)plVar5[1] < (undefined1 *)*plVar5 + 1) {
      (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,1);
    }
    else {
      uStackX_8 = CONCAT71(uStackX_8._1_7_,*(undefined1 *)*plVar5);
      *plVar5 = *plVar5 + 1;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined1 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined1)uStackX_8;
    }
    *param_2 = *param_2 + 1;
    goto code_r0x000141e1afac;
  case 0x39:
    (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x3a);
    break;
  case 0x3b:
    (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x3c);
    break;
  case 0x3d:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(undefined8 *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x128))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 8;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 8) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x3e);
    break;
  case 0x3f:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(undefined8 *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x128))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    uVar9 = *param_2;
    uStackX_8 = 0;
    *param_2 = uVar9 + 8;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(undefined8 *)((longlong)(int)(uVar9 + 8) + param_1[0xc]);
    }
    (**(code **)(*param_3 + 0x128))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 8;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 8) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x40);
    break;
  case 0x42:
  case 100:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(ulonglong *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x128))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) != 0) goto code_r0x000141e19eac;
    *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    *param_2 = *param_2 + 8;
    goto code_r0x000141e1afac;
  case 0x50:
    if ((*(byte *)(param_3 + 5) & 1) != 0) {
      *(undefined1 *)(lVar10 + -1 + lVar8) = 0x5e;
    }
    break;
  case 0x61:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStack_38._0_4_ = (undefined4)*(undefined8 *)(lVar10 + lVar8);
      uStackX_8 = CONCAT44(*(undefined4 *)(lVar10 + 8 + lVar8),(undefined4)uStack_38);
    }
    (**(code **)(*param_3 + 0x140))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      uVar9 = *param_2;
      lVar8 = param_1[0xc];
      *(ulonglong *)((int)uVar9 + lVar8) = CONCAT44((undefined4)uStackX_8,(undefined4)uStackX_8);
      *(undefined4 *)((longlong)(int)uVar9 + 8 + lVar8) = uStackX_8._4_4_;
    }
    *param_2 = *param_2 + 0xc;
code_r0x000141e1af9a:
    (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
code_r0x000141e1afac:
    (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    break;
  case 99:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(undefined8 *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x130))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 8;
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      FUN_141e11c50((longlong)(int)uVar9 + param_1[0xc]);
    }
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x16);
    break;
  case 0x65:
    uStackX_8 = 0;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = *(undefined8 *)(lVar10 + lVar8);
    }
    (**(code **)(*param_3 + 0x128))(param_3,&uStackX_8);
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(ulonglong *)((longlong)(int)*param_2 + param_1[0xc]) = uStackX_8;
    }
    uVar9 = *param_2;
    *param_2 = uVar9 + 8;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,
                           *(undefined4 *)((longlong)(int)(uVar9 + 8) + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    do {
      iVar7 = (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    } while (iVar7 != 0x66);
    break;
  case 0x69:
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT62(uVar6,*(undefined2 *)(lVar10 + lVar8));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined2 *)plVar5[1] < (undefined2 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,2);
      }
      else {
        FUN_141d78c20(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT62(uStackX_8._2_6_,*(undefined2 *)*plVar5);
      *plVar5 = *plVar5 + 2;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined2 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined2)uStackX_8;
    }
    uVar9 = *param_2;
    uVar11 = uVar9 + 2;
    *param_2 = uVar11;
    uVar4 = *(ushort *)((longlong)(int)uVar9 + param_1[0xc]);
    uVar12 = (ulonglong)uVar4;
    if ((*(byte *)(param_3 + 5) & 1) == 0) {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)((longlong)(int)uVar11 + param_1[0xc]));
    }
    plVar5 = (longlong *)param_3[1];
    if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
      }
      else {
        FUN_141d78c90(param_3,&uStackX_8);
      }
    }
    else {
      uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
      *plVar5 = *plVar5 + 4;
    }
    if ((*(byte *)(param_3 + 5) & 2) == 0) {
      *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
    }
    *param_2 = *param_2 + 4;
    (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    if (uVar4 != 0) {
      do {
        (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
        if ((*(byte *)(param_3 + 5) & 1) == 0) {
          uStackX_8 = CONCAT44(uStackX_8._4_4_,
                               *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]));
        }
        plVar5 = (longlong *)param_3[1];
        if ((undefined4 *)plVar5[1] < (undefined4 *)*plVar5 + 1) {
          if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
            (**(code **)(*param_3 + 0x150))(param_3,&uStackX_8,4);
          }
          else {
            FUN_141d78c90(param_3,&uStackX_8);
          }
        }
        else {
          uStackX_8 = CONCAT44(uStackX_8._4_4_,*(undefined4 *)*plVar5);
          *plVar5 = *plVar5 + 4;
        }
        if ((*(byte *)(param_3 + 5) & 2) == 0) {
          *(undefined4 *)((longlong)(int)*param_2 + param_1[0xc]) = (undefined4)uStackX_8;
        }
        *param_2 = *param_2 + 4;
        (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
        uVar12 = uVar12 - 1;
      } while (uVar12 != 0);
    }
    (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    break;
  case 0x6a:
    if (*(char *)(lVar10 + lVar8) == '\x04') {
      uVar11 = uVar9 + 0xd;
    }
    *param_2 = uVar11 + 1;
    break;
  case 0x6b:
    (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    (**(code **)(*param_1 + 0x2c8))(param_1,param_2,param_3);
    break;
  default:
    goto LAB_141e1b1aa;
  }
LAB_141e1b1aa:
  return uVar2;
}


