package com.github.avbox.osc.ui.navbar

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private val AppleBarHeight = 56.dp

@Composable
fun AppleBottomBar(
    tabs: List<GlassTabItem>,
    selectedIndex: Int,
    actionItem: GlassTabItem?,
    actionSlot: Int?,
    onTabSelected: (Int) -> Unit,
    onActionClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val scheme = MaterialTheme.colorScheme
    Column(
        modifier = modifier
            .fillMaxWidth()
            .background(scheme.surfaceContainerHigh)
            .windowInsetsPadding(WindowInsets.navigationBars),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(0.5.dp)
                .background(scheme.outlineVariant.copy(alpha = 0.6f)),
        )
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(AppleBarHeight),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val slotCount = tabs.size + if (actionItem != null) 1 else 0
            repeat(slotCount) { slot ->
                if (actionItem != null && slot == actionSlot) {
                    AppleTabSlot(
                        item = actionItem,
                        selected = false,
                        role = Role.Button,
                        onClick = onActionClick,
                    )
                } else {
                    val tabIndex = NavMetrics.tabIndexOfSlot(slot, actionSlot)
                    AppleTabSlot(
                        item = tabs[tabIndex],
                        selected = tabIndex == selectedIndex,
                        role = Role.Tab,
                        onClick = { onTabSelected(tabIndex) },
                    )
                }
            }
        }
    }
}

@Composable
private fun RowScope.AppleTabSlot(
    item: GlassTabItem,
    selected: Boolean,
    role: Role,
    onClick: () -> Unit,
) {
    val scheme = MaterialTheme.colorScheme
    val contentColor = if (selected) scheme.primary else scheme.onSurfaceVariant
    Column(
        modifier = Modifier
            .weight(1f)
            .fillMaxHeight()
            .selectable(selected = selected, role = role, onClick = onClick),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Icon(
            painter = painterResource(item.iconRes),
            contentDescription = null,
            tint = contentColor,
            modifier = Modifier.size(24.dp),
        )
        Text(
            text = item.label,
            color = contentColor,
            fontSize = 10.sp,
            lineHeight = 12.sp,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            textAlign = TextAlign.Center,
        )
    }
}
