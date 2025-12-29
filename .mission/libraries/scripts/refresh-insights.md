# Auto-populate PROCESS INSIGHTS and TECHNICAL LEARNINGS from metrics

# Read completed mission metrics
MISSION_ID=$(grep "id:" .mission/mission.md | cut -d' ' -f2)
COMPLETED_AT=$(date +%Y-%m-%d)

# Extract key patterns from recent missions
echo "## AUTO-GENERATED PROCESS INSIGHTS" > /tmp/process_insights.md
cat >> /tmp/process_insights.md << 'EOF'
- Pattern detection from completed missions
- Quality score tracking
- Complexity assessment accuracy
EOF

# Check for recurring issues
if grep -q "Quality Score.*85%" .mission/metrics.md 2>/dev/null; then
    echo "- ⚠️ Quality score below 100% - investigate test coverage" >> /tmp/process_insights.md
fi

if grep -q "Track 2" .mission/metrics.md | wc -l | grep -q "2"; then
    echo "- ⚠️ Multiple Track 2 missions - ensure complexity analysis is accurate" >> /tmp/process_insights.md
fi

# Update technical learnings
echo "## AUTO-GENERATED TECHNICAL LEARNINGS" > /tmp/tech_learnings.md
cat >> /tmp/tech_learnings.md << EOF
1. **Recent implementation patterns** (${COMPLETED_AT})
   - Key technical decisions and their rationale
   - Architecture patterns used
   - Code organization insights

2. **Challenges encountered**
   - Implementation obstacles
   - Design decisions and trade-offs
   - Performance considerations
EOF

echo "✅ Insights auto-populated from mission metrics"
