# Catalyst Insights & Lessons Learned

## Process Drift Patterns

### Common Misclassifications
- **Track 1 → Track 2**: Simple fixes that required new tests
- **Track 2 → Track 3**: Features that needed architectural changes

### Success Patterns
- **Accurate Track 1**: Typos, config changes, documentation updates
- **Accurate Track 2**: Single-feature additions with clear requirements

## Recommendations
- When in doubt between Track 1 and 2, choose Track 2
- Security-related changes should always be Track 3+
- UI changes often require Track 2+ due to testing complexity

## Metrics Summary
- **Total Reviews**: 0
- **Drift Events**: 0
- **Success Rate**: N/A

*This file is updated by `@catalyst.review` command*
